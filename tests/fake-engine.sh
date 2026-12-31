#!/bin/sh
# Stands in for the podman CLI in the pool tests (src/pool.rs), run through a symlink so that
# its folder is the test's own. Each call is one line of `calls`; a file `fail-load` or
# `drop-rules` there makes loading the rules fail, or succeed without leaving them behind,
# and `no-image` says the helper image is not built yet. No network exists beforehand.
# The engine has 8 CPUs, 16 GiB of memory and 90 GiB free; with `disk-full` only 1 GiB of that
# can be written without root, which `info` does not tell. `stop-fails` fails the first stop. `no-memory`,
# `low-pids`, `cpu-ignored` and `cpu-refused` are limits that do not take effect; `big-disk`
# is a runner that has written 40 GiB, and `slow` or `big-disk` one that runs until stopped.
# Committed rather than written by the test: executing a file just written races with other
# threads' forks ("Text file busy").
d=$(dirname "$0")
# One write: a call killed half way must not run into the next one's line.
line=$(printf '%s' "$*" | tr '\n' ' ')
printf '%s\n' "$line" >>"$d/calls"
# The value of the `--name=value` argument called $1 among the rest.
value() {
  flag=$1
  shift
  printf '%s\n' "$@" | sed -n "s/^$flag=\([0-9]*\)b*\$/\1/p"
}
case "$*" in
info*)
  echo "8 17179869184"
  ;;
*memory.max*)
  memory=$(value --memory "$@")
  pids=$(value --pids-limit "$@")
  cpus=$(value --cpus "$@")
  [ -z "$cpus" ] || [ ! -e "$d/cpu-refused" ] || exit 126
  quota=max
  [ -z "$cpus" ] || [ -e "$d/cpu-ignored" ] || quota=$((cpus * 100000))
  [ ! -e "$d/no-memory" ] || memory=max
  [ ! -e "$d/low-pids" ] || pids=17436
  echo "memory.max ${memory:-max}"
  echo "pids.max ${pids:-max}"
  echo "cpu.max $quota 100000"
  avail=94371840
  [ ! -e "$d/disk-full" ] || avail=1048576
  echo "disk.avail $avail"
  ;;
"start --attach"*)
  if [ -e "$d/slow" ] || [ -e "$d/big-disk" ]; then
    i=0
    while [ ! -e "$d/stopped" ] && [ "$i" -lt 100 ]; do
      sleep 0.05
      i=$((i + 1))
    done
  fi
  ;;
stop*)
  if [ -e "$d/stop-fails" ]; then
    rm "$d/stop-fails"
    exit 125
  fi
  : >"$d/stopped"
  ;;
"container inspect --size"*)
  if [ -e "$d/big-disk" ]; then echo 42949672960; else echo 1000; fi
  ;;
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
