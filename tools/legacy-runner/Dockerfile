FROM rust:1.100.1-trixie AS engine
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

FROM debian:trixie-slim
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
