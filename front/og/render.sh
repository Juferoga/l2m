#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
docker run --rm -v "$PWD":/front -w /front -e OWNER="$(id -u):$(id -g)" ubuntu:24.04 sh -c '
  set -eu
  apt-get update -qq
  apt-get install -y -qq --no-install-recommends librsvg2-bin fonts-ibm-plex fonts-jetbrains-mono pngquant >/dev/null
  rsvg-convert -w 1200 -h 630 og/og-image.svg -o public/og-image.png
  rsvg-convert -w 180 -h 180 og/apple-touch-icon.svg -o public/apple-touch-icon.png
  pngquant --force --strip --quality 85-100 --ext .png public/og-image.png public/apple-touch-icon.png
  chown "$OWNER" public/og-image.png public/apple-touch-icon.png
'
ls -l public/og-image.png public/apple-touch-icon.png
