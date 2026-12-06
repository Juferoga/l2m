FROM debian:trixie-slim
ENV DEBIAN_FRONTEND=noninteractive LANG=C.UTF-8 LC_ALL=C.UTF-8 TZ=UTC
RUN apt-get update \
 && apt-get install -y --no-install-recommends git ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && groupadd --gid 10001 fetcher \
 && useradd --uid 10001 --gid fetcher --no-create-home --home-dir /tmp --shell /usr/sbin/nologin fetcher
COPY fetch.sh /usr/local/bin/corpus-fetch
ENV HOME=/tmp GIT_TERMINAL_PROMPT=0 GIT_LFS_SKIP_SMUDGE=1 GIT_CONFIG_NOSYSTEM=1
USER fetcher
WORKDIR /repos
ENTRYPOINT ["sh", "/usr/local/bin/corpus-fetch"]
