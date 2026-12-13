FROM python:3.14-alpine3.22@sha256:6b91e66ab2a880ce9ca5a1b91c70f45963ff71ff68268df056336e1a657d5efd AS catalogo
RUN adduser -D -u 10001 catalogo
COPY catalogo/catalogo.py catalogo/catalogo.lock.json /catalogo/
USER catalogo
RUN python3 -I /catalogo/catalogo.py materializar --lock /catalogo/catalogo.lock.json --salida /tmp/catalogo

FROM rust:1-alpine@sha256:18f976945a72e7862f00f6aa3b3c96e4abb0db4316dbb098498b0eb1b936c915 AS manifiesto
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
RUN sed -i '1,/^version = /s/^version = .*/version = "0.0.0"/' Cargo.toml \
 && sed -i '/^name = "migrador-worker"$/{n;s/^version = .*/version = "0.0.0"/;}' Cargo.lock

FROM rust:1-alpine@sha256:18f976945a72e7862f00f6aa3b3c96e4abb0db4316dbb098498b0eb1b936c915 AS build
RUN apk add --no-cache musl-dev
ARG CARGO_PROFILE_RELEASE_LTO
ARG CARGO_PROFILE_RELEASE_CODEGEN_UNITS
WORKDIR /src
COPY --from=manifiesto /src/Cargo.toml /src/Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && touch src/lib.rs && cargo build --release --locked && rm -rf src target/release/deps/migrador_worker* target/release/deps/libmigrador_worker* target/release/migrador-worker*
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN touch src/main.rs src/lib.rs && cargo build --release --locked --bin migrador-worker && test "$(./target/release/migrador-worker version)" != ""

FROM alpine:3.25@sha256:69447917796609cfd4bc55d0e4989e311549510ca3c5ee4eb768e25dce5f78bc
RUN apk upgrade --no-cache && apk add --no-cache ca-certificates tini && adduser -D -u 10001 migrador
COPY --from=build /src/target/release/migrador-worker /usr/local/bin/migrador-worker
COPY --from=catalogo --chown=root:root /tmp/catalogo /opt/migrador/catalogo
USER migrador
ENV RUST_LOG=info
EXPOSE 9091
ENTRYPOINT ["/sbin/tini", "--", "/usr/local/bin/migrador-worker"]
