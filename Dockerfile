FROM rust:alpine AS builder
WORKDIR /app
RUN apk add --no-cache pkgconf
COPY Cargo.toml Cargo.lock ./
COPY ./migration ./migration
COPY ./src ./src


FROM builder AS app-builder
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --bin rv-rust-backend \
    && mkdir /out && cp target/release/rv-rust-backend /out/

FROM builder AS seed-builder
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --bin seed \
    && mkdir /out && cp target/release/seed /out/

FROM builder AS migration-builder
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release -p migration \
    && mkdir /out && cp target/release/migration /out/

FROM alpine AS runtime
WORKDIR /app
RUN apk add --no-cache ca-certificates

FROM runtime AS app
COPY --from=app-builder /out/rv-rust-backend ./
EXPOSE 4040
CMD ["./rv-rust-backend"]

FROM runtime AS seed
COPY --from=seed-builder /out/seed ./
CMD ["./seed"]

FROM runtime AS migration
COPY --from=migration-builder /out/migration ./
CMD ["./migration", "up"]
