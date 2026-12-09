FROM rust:1.100.1-trixie@sha256:81a87d0b3d296888fc77f27fa8cd09a17b211a77f029254cbd6e67d148ec4539 AS manifiesto
WORKDIR /src
COPY worker/Cargo.toml worker/Cargo.lock ./
RUN sed -i '1,/^version = /s/^version = .*/version = "0.0.0"/' Cargo.toml \
 && sed -i '/^name = "migrador-worker"$/{n;s/^version = .*/version = "0.0.0"/;}' Cargo.lock

FROM rust:1.100.1-trixie@sha256:81a87d0b3d296888fc77f27fa8cd09a17b211a77f029254cbd6e67d148ec4539 AS engine
ENV CARGO_PROFILE_RELEASE_LTO=false \
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
WORKDIR /src
COPY --from=manifiesto /src/Cargo.toml /src/Cargo.lock ./
RUN mkdir src \
 && echo 'fn main() {}' > src/main.rs \
 && touch src/lib.rs \
 && cargo build --release --locked \
 && rm -rf src target/release/deps/migrador_worker* target/release/deps/libmigrador_worker* target/release/migrador-worker*
COPY worker/Cargo.toml worker/Cargo.lock ./
COPY worker/src ./src
RUN touch src/main.rs src/lib.rs \
 && cargo build --release --locked --bin migrador-worker \
 && test "$(./target/release/migrador-worker version)" != ""

# Pruebas #[ignore] del motor (compilación y ejecución en los cinco destinos).
# Mismos paquetes de Debian trixie que la imagen final. Las herramientas y las
# dependencias en perfil de test van antes del código del motor: un cambio en
# worker/src solo recompila el crate y no reinstala el JDK ni Go. CI construye
# este stage en el job `ignoradas`; `make image` no lo construye.
FROM rust:1.100.1-trixie@sha256:81a87d0b3d296888fc77f27fa8cd09a17b211a77f029254cbd6e67d148ec4539 AS herramientas
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      gnucobol3 \
      fp-compiler \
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
    CGO_ENABLED=0 \
    GOCACHE=/cache/go \
    CARGO_INCREMENTAL=0 \
    CARGO_PROFILE_DEV_DEBUG=0
RUN cd /tmp && go build std
WORKDIR /src
COPY --from=manifiesto /src/Cargo.toml /src/Cargo.lock ./
RUN mkdir src \
 && echo 'fn main() {}' > src/main.rs \
 && touch src/lib.rs \
 && cargo test --locked --no-run \
 && rm -rf src target/debug/deps/migrador_worker* target/debug/deps/libmigrador_worker* target/debug/migrador-worker*

FROM herramientas AS ignoradas
COPY worker/Cargo.toml worker/Cargo.lock ./
COPY worker/src ./src
COPY worker/tests ./tests
COPY samples /samples
RUN touch src/main.rs src/lib.rs \
 && find "$GOCACHE" -type f -exec touch {} + \
 && cargo test --locked --tests -- --ignored

FROM debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0
ENV DEBIAN_FRONTEND=noninteractive \
    LANG=C.UTF-8 \
    LC_ALL=C.UTF-8 \
    TZ=UTC
# Una capa por toolchain grande en vez de una sola de ~530 MB: en CI las capas
# salen de la caché de GitHub Actions y BuildKit las descarga en paralelo; un
# solo blob grande se baja en serie y tardaba casi tres minutos.
RUN apt-get update \
 && apt-get install -y --no-install-recommends openjdk-21-jdk-headless \
 && rm -rf /var/lib/apt/lists/*
RUN apt-get update \
 && apt-get install -y --no-install-recommends rustc \
 && rm -rf /var/lib/apt/lists/*
RUN apt-get update \
 && apt-get install -y --no-install-recommends golang-go \
 && rm -rf /var/lib/apt/lists/*
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      gnucobol3 \
      fp-compiler \
      nodejs \
      python3 \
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
