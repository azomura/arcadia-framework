FROM rust:1.100-bookworm AS builder

WORKDIR /workspace

COPY Cargo.toml Cargo.lock LICENSE README.md ./
COPY runtime ./runtime
COPY macros ./macros

RUN cargo package --locked -p arcad-macros \
    && cargo package --locked -p arcad \
    && mkdir /packages \
    && cp target/package/*.crate /packages/

FROM scratch

LABEL org.opencontainers.image.title="Arcad packages"
LABEL org.opencontainers.image.description="Published Cargo packages for the Arcad Rust backend framework"
LABEL org.opencontainers.image.source="https://github.com/azomura0/arcad"

COPY --from=builder /packages/ /packages/
