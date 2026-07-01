FROM rust:1.83.0-bookworm AS builder
RUN apt-get update && apt-get install -y --no-install-recommends cmake pkg-config && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY .cargo .cargo
COPY protocol protocol
COPY proofs proofs
COPY services services
COPY clients clients
COPY tools tools
RUN cargo build --locked --release -p ziq_cli

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /srv/ziq
COPY --from=builder /src/target/release/ziq /usr/local/bin/ziq
COPY config/*.toml config/
USER 10001:10001
ENTRYPOINT ["/usr/local/bin/ziq"]
CMD ["api"]

# Build context is the repository root. The dependency layer uses the committed
# workspace manifest and lockfile. Only Rust source packages and the maintainer crate
# participate in compilation. The synthetic window archive is a separate dataset and
# is never copied into the runtime filesystem.
#
# The runtime process reads TOML from /srv/ziq/config. Mount credentials at the
# configured paths with read permission for the container UID. Check the image
# entrypoint using the help command before attaching a database. Start the writer
# with index and the reader with api.
#
# Keep the proof workstation separate from this image. The service binary excludes
# the guest toolchain and does not issue local receipts. Do not add a witness to any
# container layer, including an intermediate build stage.
#
#
#
#
#
# Build from the root with `docker build -f infra/containers/Dockerfile -t ziq:1.0.0-rc.4 .`.
# Compose expects existing PostgreSQL and RPC services reachable from its network.
# Use container-reachable addresses in config and bind listeners on all container
# interfaces. Publish only the intended ports.
#
#
#
# For Kubernetes provision the namespace and a Secret named ziq-runtime with keys
# database.secret and zcash.cookie. Apply the raw manifests in namespace, indexer,
# api and hpa order, or install the chart in a separate namespace. Supply a published
# image and reachable RPC URL. The API mounts only the database secret. Restrict
# metrics, gRPC and raw RPC access with cluster network policy. Terminate TLS at the
# ingress. Scale the reader independently and keep one writer.
