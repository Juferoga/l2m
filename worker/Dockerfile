FROM python:3.13-alpine3.22 AS catalogo
RUN adduser -D -u 10001 catalogo
COPY catalogo/catalogo.py catalogo/catalogo.lock.json /catalogo/
USER catalogo
RUN python3 -I /catalogo/catalogo.py materializar --lock /catalogo/catalogo.lock.json --salida /tmp/catalogo

FROM rust:1-alpine AS build
RUN apk add --no-cache musl-dev
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && touch src/lib.rs && cargo build --release --locked && rm -rf src target/release/deps/migrador_worker* target/release/deps/libmigrador_worker* target/release/migrador-worker*
COPY src ./src
RUN touch src/main.rs src/lib.rs && cargo build --release --locked --bin migrador-worker && test "$(./target/release/migrador-worker version)" != ""

FROM alpine:3.22
RUN apk add --no-cache ca-certificates tini && adduser -D -u 10001 migrador
COPY --from=build /src/target/release/migrador-worker /usr/local/bin/migrador-worker
COPY --from=catalogo --chown=root:root /tmp/catalogo /opt/migrador/catalogo
USER migrador
ENV RUST_LOG=info
EXPOSE 9091
ENTRYPOINT ["/sbin/tini", "--", "/usr/local/bin/migrador-worker"]
