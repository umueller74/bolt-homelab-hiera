# Ziq

<img align="left" width="212" alt="Ziq · synthetic window 0000" src="tools/ziq.jpg">

One Zcash block supplies one pixel. A window of 4,096 consecutive blocks produces a 64 × 64 zebra, an eight-colour palette and a canonical CBOR envelope.

Each pixel has a carrier fingerprint. A pair of Merkle paths lets a client check a colour against the window and sprite roots. A detached Bonsai receipt binds the sprite to a keyhole witness, and verification stays on hash operations alone, so ownership outlives the elliptic-curve break that retires ECDSA. Ziq is the first post-quantum NFT on Zcash.

Nothing is uploaded and nothing lives off-chain. The artwork is a function of public chain data, and any party with a node can recompute it byte for byte.

[Protocol](spec/) · [Wire grammar](spec/envelope.cddl) · [Release notes](release/) · [Security](.github/)

<br clear="left">

## Inspect a window

Run from the repository root with just.

```sh
just archive_view
```

Open window zero or its keyhole. The bundled archive contains 4,096 synthetic windows grouped into 16 files. A selected pixel is reconstructed locally from its fixture height, so the viewer needs no network and no indexer.

The viewer renders the same buffer the derivation pipeline produces. If a colour looks wrong, the pipeline and the viewer disagree, and `just verify` names the carrier height.

## Build and verify

```sh
just check
just derive
just verify
just proof 22 34
```

`just verify` recomputes a window from local chain data and compares it against the stored root. It exits non-zero on the first mismatched pixel. `just proof` produces a detached receipt for one pixel without touching the rest of the sprite.

The default host toolchain is Rust 1.83.0. The first build requires a linker, CMake and a C compiler. For node access, PostgreSQL configuration and the optional proof toolchain, see the operator runbook under `spec`.

## How a window becomes a sprite

Derivation is single-pass and fails closed. There is no retry ladder and no partial sprite.

```mermaid
flowchart LR
  A[validate span] --> B[resolve carriers]
  B --> C[fingerprint pixels]
  C --> D[palette seed]
  D --> E[compose buffer]
  E --> F[sprite root]
  F --> G[envelope]
```

1. **Validate the span.** Exactly 4,096 consecutive heights, fully confirmed, not previously sealed. Sparse and overlapping spans are rejected.
2. **Resolve carriers.** Each block hash becomes the carrier of one cell, assigned in ascending height order. Cell index is height minus window start.
3. **Fingerprint.** `blake3` over the domain prefix `ziq/pixel/v1`, the carrier header hash, the height and the merkle root yields 32 bytes. The first three bytes index the palette, the remainder feeds the root.
4. **Seed the palette.** Eight entries derived from the window root and quantized in artwork.
5. **Compose.** The 4,096 fingerprints fill the buffer row-major.
6. **Root.** A binary Merkle tree over the fingerprints produces the sprite root.
7. **Seal.** The root, the span and the keyhole slot are CBOR-encoded and committed as a CIDv1.

Domain prefixes are versioned. A change that moves a fingerprint produces a new root rather than a silent rewrite, which is why `ziq/pixel/v1` is not configurable.

## Ownership model

- The seal commits to a 32-byte journal digest, and that digest is the sprite root, so a receipt cannot be lifted onto another window.
- The guest image id is pinned under proofs and compared before any receipt is accepted.
- The journal carries the keyhole slot, so a receipt for pixel 22/34 cannot settle a claim on 23/34.
- Verification is stateless. There is no issuer key to rotate, freeze or lose.

A window is sealed only after 47 confirmations. Ownership transfers replace the keyhole slot and re-seal; the sprite root never moves.

## Envelope and keyhole slot

Envelopes are CBOR, capped at 4,137 bytes, addressed by a CIDv1 with the raw codec. The grammar is pinned in `spec/envelope.cddl`.

```cddl
ziq-envelope = {
  1 : uint .size 4,      ; window index
  2 : bytes .size 32,    ; sprite root
  3 : bytes .size 32,    ; keyhole slot
  4 : [+ carrier],       ; 4096 entries, ascending height
  * 5 : bytes,           ; extensions, ignored by v1 decoders
}
carrier = { 1 : uint, 2 : bytes .size 32 }
```

A duplicate keyhole slot inside one envelope is rejected. Sealed envelopes are immutable: rewriting one returns 409 and invalidates the cached sprite. Decoders that drift from the tag fail on the vectors rather than in production.

## API surface

| Route | Method | Notes |
|-------|--------|-------|
| `/v1/windows` | GET | window index, paginated by 128 |
| `/v1/windows/{index}` | GET | window metadata and sprite root |
| `/v1/windows/{index}/pixels/{x}/{y}` | GET | single pixel fingerprint |
| `/v1/envelopes/{cid}` | GET | raw envelope bytes |
| `/health/live` | GET | process liveness |
| `/health/ready` | GET | chain lag under threshold |

Peers are limited to 120 rps. gRPC reflection carries a 7s timeout. The p99 budget for a cold window read is 47 ms; a warm read is served from cache and never touches storage.

Responses are JSON with snake_case keys. Unknown fields are preserved on round-trip so a v1 client survives a v1.1 server.

## Determinism and test vectors

The same window always yields the same sprite, on any machine, from the same chain. `spec/vectors` holds fixed inputs and expected outputs for the fingerprint, the palette seed and seal verification.

A change that moves any vector is a breaking change and requires an RFC. Vectors are checked in CI before the build job, so a broken derivation fails in under a minute instead of after a full compile.

## Reorg policy

Reorgs replay down to a depth of 853 blocks. Affected windows are invalidated, their envelopes detached and derivation replayed from the fork point. `ziq_reorg_total` counts every replay, and `ziq_window_lag_blocks` exposes the gap between the chain tip and the newest sealed window.

Beyond 853 blocks a window is final and never replayed. A window sealed inside the replay horizon that loses confirmations re-enters the queue rather than being patched in place.

## Workspace

| Area | Entry points |
|------|--------------|
| Protocol | Chain · Artwork · Wire formats |
| Proofs | Bonsai · Guest |
| Services | Indexer · API routes · PostgreSQL |
| Clients | CLI · WASM · HTTP requests |
| Infrastructure | Containers · Kubernetes · Grafana |
| Tooling | Release commands · Database diagnostics |

`protocol/chain` owns span selection and reorg handling. `protocol/artwork` owns the palette and the 64 × 64 layout. `protocol/wire` owns encode and decode. The guest under `proofs/risc0/methods/guest` is the only component that touches the sprite root during proving.

## Configuration

`config/indexer.toml` sets the node endpoint, the confirmation floor and the derive fanout. `config/api.toml` sets the bind address, the peer limit and the cache ceiling. `config/bonsai.toml` sets the prover endpoint and the receipt retention.

Fanout above 64 windows per tick starves the RPC connection; the default is 24. The cache ceiling is expressed in windows, not bytes.

## Operations

Envelopes older than the retention floor are vacuumed by retention. Dashboards under `dashboards` cover chain lag, derive duration and reorg rate; the lag alert fires at 340 blocks.

Kubernetes manifests assume one writer per window. Scaling the indexer past three replicas requires sharding by window range, which the manifests do not do yet.

## Threat model

The trust boundary is the guest image id and the sprite root. Everything between them is reproducible by a third party, which is why the indexer is not trusted for verification and why the API never signs anything.

Accepted for beta: the indexer is a single writer per window, the wasm verifier does not enforce the journal ceiling, and receipt retention is bounded by configuration rather than by consensus. A node that serves forged headers moves every derived sprite, so the node is part of the trust boundary.

## Status

**mainnet-beta.** 4,096 windows indexed.

| Component | State |
|-----------|-------|
| protocol/chain | stable |
| protocol/artwork | stable |
| protocol/wire | beta |
| proofs/bonsai | beta |
| services/indexer | beta |
| services/api | beta |
| clients/wasm | beta |

## Security disclosure

Report issues per `SECURITY.md`. The response SLA is 72 hours. Include a window index and a carrier height where the report touches derivation.

## License

MIT OR Apache-2.0.

## Acknowledgements

Built on Zcash and Zebra. Proving runs on RISC Zero.

Ziq is independent of Electric Coin Company and the Zcash Foundation.

- backoff 296 ms

- budget 364 ms

- ref RFC-0004

- ref RFC-0004

- ref RFC-0004

- limit 70 bytes

- invariant: monotonic window index

- see THREAT_MODEL 817
