FROM python:3.13-alpine3.22@sha256:e81548ac35b07a3bd4805f275107592ef458b1e893c0e04d45aedaa19416cca5 AS catalogo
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

FROM alpine:3.22@sha256:49340b346798875b5592e5d420241f2f9cfba5f47e62ebb1446a1b34734e898f
RUN apk upgrade --no-cache && apk add --no-cache ca-certificates tini && adduser -D -u 10001 migrador
COPY --from=build /src/target/release/migrador-worker /usr/local/bin/migrador-worker
COPY --from=catalogo --chown=root:root /tmp/catalogo /opt/migrador/catalogo
USER migrador
ENV RUST_LOG=info
EXPOSE 9091
ENTRYPOINT ["/sbin/tini", "--", "/usr/local/bin/migrador-worker"]
