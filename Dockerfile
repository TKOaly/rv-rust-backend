FROM rust:alpine AS builder
WORKDIR /app
RUN apk add --no-cache build-base pkgconf openssl-dev

FROM builder AS app-builder
COPY Cargo.toml Cargo.lock
COPY ./src ./src
CMD ["cargo", "build", "--release"]

FROM builder AS seed-builder
COPY Cargo.toml Cargo.lock
COPY ./src ./src
CMD ["cargo", "build", "--bin", "seed"]

FROM builder AS migration-builder
COPY ./migration .
CMD ["cargo", "build", "--release"]

FROM alpine AS runtime
WORKDIR /app
RUN apk add --no-cache ca-certificates libgcc libstdc++ openssl

FROM runtime AS app
COPY --from=app-builder /app/target/release/rv-rust-backend ./
EXPOSE 4040
CMD ["./rv-rust-backend"]

FROM runtime AS seed
COPY --from=seed-builder /app/target/release/seed ./
CMD ["./seed"]

FROM runtime AS migration-builder
COPY --from=builder /app/target/release/migration ./
CMD ["./migration", "up"]

FROM app-builder AS test
COPY ./migration ./migration
CMD ["cargo", "test", "--all-targets"]
