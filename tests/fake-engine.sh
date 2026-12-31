#!/bin/sh
# Stands in for the podman CLI in the pool tests (src/pool.rs), run through a symlink so that
# its folder is the test's own. Each call is one line of `calls`; a file `fail-load` or
# `drop-rules` there makes loading the rules fail, or succeed without leaving them behind,
# and `no-image` says the helper image is not built yet. No network exists beforehand.
# Committed rather than written by the test: executing a file just written races with other
# threads' forks ("Text file busy").
d=$(dirname "$0")
printf '%s' "$*" | tr '\n' ' ' >>"$d/calls"
echo >>"$d/calls"
case "$*" in
*"--network host"*)
  echo '1: lo    inet 127.0.0.1/8 scope host lo'
  echo '2: eth0    inet 203.0.113.7/24 scope global eth0'
  ;;
*resolv.conf*) echo 'nameserver 10.89.0.1' ;;
*"nft -f"*)
  cat >"$d/rules"
  [ ! -e "$d/fail-load" ] || exit 1
  ;;
*"nft list"*) [ -e "$d/drop-rules" ] || cat "$d/rules" ;;
inspect*) echo 10.89.0.2 ;;
"network inspect"*) exit 1 ;;
"image exists"*) [ ! -e "$d/no-image" ] || exit 1 ;;
esac
exit 0
