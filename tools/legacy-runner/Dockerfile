FROM rust:1.100.1-trixie@sha256:81a87d0b3d296888fc77f27fa8cd09a17b211a77f029254cbd6e67d148ec4539 AS engine
WORKDIR /src
COPY worker/Cargo.toml worker/Cargo.lock ./
RUN mkdir src \
 && echo 'fn main() {}' > src/main.rs \
 && touch src/lib.rs \
 && cargo build --release --locked \
 && rm -rf src target/release/deps/migrador_worker* target/release/deps/libmigrador_worker* target/release/migrador-worker*
COPY worker/src ./src
RUN touch src/main.rs src/lib.rs \
 && cargo build --release --locked --bin migrador-worker \
 && test "$(./target/release/migrador-worker version)" != ""

# Pruebas #[ignore] del motor (compilación y ejecución en los cinco destinos).
# Mismos paquetes de Debian trixie que la imagen final. CI construye este stage
# en el job equivalence; `make image` no lo construye.
FROM engine AS ignoradas
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      openjdk-21-jdk-headless \
      nodejs \
      python3 \
      golang-go \
 && rm -rf /var/lib/apt/lists/*
ENV LANG=C.UTF-8 \
    LC_ALL=C.UTF-8 \
    TZ=UTC \
    GOFLAGS=-mod=mod \
    GOPROXY=off \
    GOTOOLCHAIN=local \
    GOTELEMETRY=off \
    CGO_ENABLED=0
COPY worker/tests ./tests
RUN cargo test --locked --tests -- --ignored

FROM debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0
ENV DEBIAN_FRONTEND=noninteractive \
    LANG=C.UTF-8 \
    LC_ALL=C.UTF-8 \
    TZ=UTC
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      gnucobol3 \
      fp-compiler \
      openjdk-21-jdk-headless \
      nodejs \
      python3 \
      golang-go \
      rustc \
      make \
 && rm -rf /var/lib/apt/lists/* \
 && groupadd --gid 10001 runner \
 && useradd --uid 10001 --gid runner --no-create-home --home-dir /tmp --shell /usr/sbin/nologin runner \
 && mkdir -p /work/out \
 && chown runner:runner /work/out
COPY --from=engine /src/target/release/migrador-worker /usr/local/bin/migrador-worker
ENV HOME=/tmp \
    GOCACHE=/tmp/go-cache \
    GOPATH=/tmp/go \
    GOFLAGS=-mod=mod \
    GOPROXY=off \
    GOTOOLCHAIN=local \
    GOTELEMETRY=off \
    CGO_ENABLED=0 \
    PYTHONDONTWRITEBYTECODE=1
USER runner
WORKDIR /work
CMD ["bash"]
