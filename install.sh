#!/bin/sh
# Fetch a runpool release, check it against SHA256SUMS and hand over to `runpool install`.
# RUNPOOL_VERSION pins a tag (default: latest); RUNPOOL_RELEASE_URL replaces the download
# location with a directory or URL holding the archives and SHA256SUMS.
set -eu
rel=https://github.com/yuma-seno/runpool/releases
base=${RUNPOOL_RELEASE_URL:-${RUNPOOL_VERSION:+$rel/download/$RUNPOOL_VERSION}}
base=${base:-$rel/latest/download}
case $base in /*) base=file://$base ;; esac
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) t=x86_64-unknown-linux-musl ;;
  Linux-aarch64 | Linux-arm64) t=aarch64-unknown-linux-musl ;;
  Darwin-arm64) t=aarch64-apple-darwin ;;
  Darwin-x86_64) t=x86_64-apple-darwin ;;
  *) echo "runpool: no release for $(uname -s) $(uname -m)" >&2; exit 1 ;;
esac
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
curl -fsSL "${base%/}/SHA256SUMS" -o "$tmp/SHA256SUMS"
line=$(grep "runpool-.*-$t\.tar\.gz\$" "$tmp/SHA256SUMS" | head -n 1)
[ -n "$line" ] || { echo "runpool: SHA256SUMS has no entry for $t" >&2; exit 1; }
want=${line%% *}
name=${line##* }
name=${name#\*}
curl -fsSL "${base%/}/$name" -o "$tmp/$name"
got=$( (sha256sum "$tmp/$name" 2>/dev/null || shasum -a 256 "$tmp/$name") | cut -d ' ' -f 1)
[ "$got" = "$want" ] || { echo "runpool: SHA-256 mismatch for $name" >&2; exit 1; }
tar -xzf "$tmp/$name" -C "$tmp"
"$tmp/${name%.tar.gz}/runpool" install </dev/null
