# Changelog

Changes follow Keep a Changelog. Version headings identify protocol revisions. Incident entries describe regression scenarios.

## [Unreleased]

- Group 4096 records in 16 files and compute pixel fingerprints on demand. The rows profile below describes the earlier archive format.

## [Compact archive preview]

### Added

- Compact synthetic fixture profile with 64 independently addressable shards and an offline pixel inspector.
- Per-window sample hash and full fingerprint hash. The archive verifier checks both against deterministic reconstruction.
- Indexed display of stored and computed fingerprints. The inspector recomputes the selected fingerprint before comparing it with stored bytes.

### Changed

- Store 21 complete fingerprint rows in each window while retaining all 4096 indexed pigments. Archive consumers must recognize ziq/fixture/rows/v1. The envelope version and ordered CID commitment remain unchanged.

## [1.0.0-rc.4]

### Added

- Detached succinct STARK receipts with an owner pin and a 64-byte guest journal.
- gRPC head and query services, WASM inclusion checks and rolling peer budgets.

### Changed

- Publish the window, all pixel rows and canonical envelope in one Postgres transaction.

## [0.7.3]

### Fixed

- fix palette seed drift on window boundary
- Incident drill W-17. Selecting a neighbouring carrier for the second palette changes the buffer. Bind the seed to the current window root. Replay from the first differing root.

## [0.7.2]

### Changed

- tighten envelope limits to 4137 bytes
- Reject indefinite CBOR tuples and non-minimal integer widths before accepting a CID.

## [0.7.1]

### Fixed

- Incident drill W-11. A stale terminal survives if only pixel rows are deleted. Cascade deletion from windows and resume at the earliest invalid index.

## [0.7.0]

### Added

- Mainnet window selection, eight indexed pigments, row-major pixel fingerprints and a depth-twelve sprite tree.

- ref RFC-0007

- revisit at 406 blocks

- fanout 187

- revisit at 350 blocks

- fanout 192

- ref RFC-0006

- ref RFC-0006
