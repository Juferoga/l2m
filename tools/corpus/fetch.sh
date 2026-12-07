set -euf
name="$1"
url="$2"
commit="$3"
extensions="$4"
prune="${5:-}"
case "$url" in
  https://github.com/*) ;;
  *) echo "url no permitida: $url" >&2; exit 2 ;;
esac
case "$name" in
  *[!A-Za-z0-9._-]*|"") echo "nombre no permitido: $name" >&2; exit 2 ;;
esac
case "$commit" in
  *[!0-9a-f]*) echo "commit no válido: $commit" >&2; exit 2 ;;
esac
[ ${#commit} -eq 40 ] || { echo "commit no válido: $commit" >&2; exit 2; }
g() {
  git -c core.hooksPath=/dev/null -c core.symlinks=false -c protocol.file.allow=never \
      -c protocol.ext.allow=never -c submodule.recurse=false -c core.fsmonitor=false \
      -c advice.detachedHead=false -c filter.lfs.smudge= -c filter.lfs.process= -c filter.lfs.required=false "$@"
}
work="/repos/.$name.tmp"
marker="/repos/.$name.commit"
if [ -d "/repos/$name" ] && [ -f "$marker" ] && [ "$(cat "$marker")" = "$commit" ]; then
  echo "$name $commit ya descargado"
  exit 0
fi
rm -f "$marker"
rm -rf "$work" "/repos/$name"
g clone --quiet --depth 1 --no-recurse-submodules --no-tags "$url" "$work"
head="$(g -C "$work" rev-parse HEAD)"
if [ "$head" != "$commit" ]; then
  g -C "$work" fetch --quiet --depth 1 --no-recurse-submodules --no-tags origin "$commit"
  g -C "$work" checkout --quiet --detach FETCH_HEAD
  head="$(g -C "$work" rev-parse HEAD)"
fi
[ "$head" = "$commit" ] || { echo "$name: HEAD $head no coincide con $commit" >&2; exit 3; }
rm -rf "$work/.git"
find "$work" -type l -delete
for dir in $prune; do
  case "$dir" in
    *..*|/*) echo "prune no permitido: $dir" >&2; exit 2 ;;
  esac
  rm -rf "$work/$dir"
done
expr=""
for ext in $(echo "$extensions" | tr ',' ' '); do
  expr="$expr ! -iname *.$ext"
done
find "$work" -type f $expr -delete
find "$work" -type f -size +1M -delete
find "$work" -depth -type d -empty -delete
mkdir -p "$work"
chmod -R a-x+X,go-w "$work"
mv "$work" "/repos/$name"
echo "$commit" > "$marker"
files="$(find "/repos/$name" -type f | wc -l)"
bytes="$(du -sb "/repos/$name" | cut -f1)"
echo "$name $commit archivos=$files bytes=$bytes"
