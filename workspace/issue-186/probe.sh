#!/usr/bin/env bash
# Probe for runpool#186: isolation with rootless podman only. Changes nothing on
# the host; every object it creates is named rp-probe-* and removed on exit.
# Usage: bash probe.sh [LAN_URL]   (Linux, or inside `podman machine ssh`)
set -u
LAN_URL=${1:-}   # optional: a device on your LAN, e.g. http://192.168.1.1/
RUNNER=ghcr.io/actions/actions-runner:latest
HELPER=localhost/rp-probe-helper
CAPS_OFF=(--cap-drop NET_ADMIN --cap-drop NET_RAW)

cleanup() {
  podman rm -f -t0 rp-probe-runner >/dev/null 2>&1; podman rm -f -t0 rp-probe-helper rp-probe-cache rp-probe-other rp-probe-lim >/dev/null 2>&1
  podman network rm -f rp-probe-a rp-probe-b >/dev/null 2>&1
  [ -n "${HOSTSRV:-}" ] && kill "$HOSTSRV" 2>/dev/null
  [ -n "${EMPTY:-}" ] && rmdir "$EMPTY" 2>/dev/null
}
trap cleanup EXIT
cleanup

res() { printf 'RESULT %-52s %s\n' "$1" "$2"; }
echo "== environment"
uname -r
podman info --format 'podman={{.Version.Version}} rootless={{.Host.Security.Rootless}} cgroup={{.Host.CgroupManager}}/{{.Host.CgroupsVersion}} controllers={{.Host.CgroupControllers}} net={{.Host.NetworkBackend}}'

podman build -q -t $HELPER - >/dev/null <<'EOF' || exit 1
FROM docker.io/library/alpine:3
RUN apk add -q nftables busybox-extras
EOF
podman pull -q $RUNNER >/dev/null || exit 1
# Without a systemd user session aardvark-dns cannot start; fall back to no network DNS.
NETOPT=(); DNS=()
podman network create rp-probe-a >/dev/null
if ! podman run --rm --network rp-probe-a $HELPER true >/dev/null 2>&1; then
  echo "network DNS unavailable: using --disable-dns + --dns 1.1.1.1"
  NETOPT=(--disable-dns); DNS=(--dns 1.1.1.1)
  podman network rm -f rp-probe-a >/dev/null; podman network create "${NETOPT[@]}" rp-probe-a >/dev/null
fi
podman network create "${NETOPT[@]}" rp-probe-b >/dev/null
podman run -d --name rp-probe-cache --network rp-probe-a $HELPER httpd -f -p 8080 -h /etc >/dev/null
podman run -d --name rp-probe-other --network rp-probe-b $HELPER httpd -f -p 443 -h /etc >/dev/null
# Serves an empty directory only.
EMPTY=$(mktemp -d); python3 -m http.server 8899 --bind 0.0.0.0 -d "$EMPTY" >/dev/null 2>&1 & HOSTSRV=$!
sleep 2
ip_of() { podman inspect -f '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' "$1"; }
CACHE=$(ip_of rp-probe-cache); OTHER=$(ip_of rp-probe-other)
GW=$(podman network inspect -f '{{(index .Subnets 0).Gateway}}' rp-probe-a)
HOSTIP=$(ip -4 route get 1.1.1.1 | sed -n 's/.* src \([0-9.]*\).*/\1/p')
LANGW=$(ip -4 route show default | awk '{print $3; exit}')
echo "cache=$CACHE other=$OTHER gw=$GW host=$HOSTIP lan_gw=$LANGW"

RULES="table inet rp {
 chain out {
  type filter hook output priority 0; policy drop;
  oif lo accept
  ct state established,related accept
  meta nfproto ipv6 drop
  ip daddr { $GW, 1.1.1.1 } udp dport 53 accept
  ip daddr { $GW, 1.1.1.1 } tcp dport 53 accept
  ip daddr $CACHE tcp dport 8080 accept
  ip daddr { 0.0.0.0/8, 10.0.0.0/8, 100.64.0.0/10, 127.0.0.0/8, 169.254.0.0/16, 172.16.0.0/12, 192.168.0.0/16, 224.0.0.0/3 } reject
  tcp dport { 80, 443 } accept
 }
}"

# try <url> : open|blocked, as the job user inside the runner
try() { podman exec rp-probe-runner curl -s -o /dev/null -m 6 "$1" >/dev/null 2>&1; [ $? -eq 0 ] && echo open || echo blocked; }
matrix() {
  res "$1 github.com:443" "$(try https://api.github.com/)"
  res "$1 cache on own network" "$(try http://$CACHE:8080/hostname)"
  res "$1 other repo's network" "$(try http://$OTHER:443/hostname)"
  res "$1 host:8899 by address" "$(try http://$HOSTIP:8899/)"
  res "$1 host.containers.internal:8899" "$(try http://host.containers.internal:8899/)"
  res "$1 cloud metadata 169.254.169.254" "$(try http://169.254.169.254/metadata/instance)"
  [ -n "$LAN_URL" ] && res "$1 LAN $LAN_URL" "$(try "$LAN_URL")"
}

for NS in default nomap; do
  echo "== userns=$NS"
  U=(); [ $NS = default ] || U=(--userns=$NS)
  podman rm -f -t0 rp-probe-runner >/dev/null 2>&1; podman rm -f -t0 rp-probe-helper >/dev/null 2>&1
  if ! err=$(podman run -d --name rp-probe-helper --network rp-probe-a "${DNS[@]}" "${U[@]}" --cap-drop all --cap-add NET_ADMIN $HELPER sleep 3600 2>&1); then
    res "$NS helper starts" "no: $err"; continue
  fi
  # The runner shares the helper's user namespace as well as its network one.
  J=(); [ $NS = default ] || J=(--userns=container:rp-probe-helper)
  if ! err=$(podman run -d --name rp-probe-runner --network container:rp-probe-helper "${J[@]}" "${CAPS_OFF[@]}" --user runner --entrypoint sleep $RUNNER 3600 2>&1); then
    res "$NS runner joins helper network" "no: $err"; continue
  fi
  res "$NS runner joins helper network" yes
  echo "uid_map: $(podman exec rp-probe-runner cat /proc/self/uid_map | tr -s ' \n' ' ')"
  res "$NS sudo works" "$(podman exec rp-probe-runner sudo -n id -u 2>&1 | grep -qx 0 && echo yes || echo no)"
  [ $NS = default ] && matrix "$NS no-rules:"
  if ! err=$(echo "$RULES" | podman exec -i rp-probe-helper nft -f - 2>&1); then
    res "$NS nft rules load" "no: $err"; continue
  fi
  res "$NS nft rules load" yes
  matrix "$NS rules:"
  podman exec rp-probe-runner sh -c 'sudo apt-get update -qq && sudo apt-get install -y -qq nftables' >/dev/null 2>&1
  res "$NS apt-get through the filter" "$(podman exec rp-probe-runner test -x /usr/sbin/nft && echo yes || echo no)"
  res "$NS job: sudo nft flush ruleset" "$(podman exec rp-probe-runner sudo nft flush ruleset >/dev/null 2>&1 && echo SUCCEEDED-BAD || echo refused)"
  res "$NS job: sudo unshare -Urn then flush, host still blocked" "$(podman exec rp-probe-runner sh -c 'sudo unshare -Urn nft flush ruleset' >/dev/null 2>&1; try http://$HOSTIP:8899/)"
done

echo "== limits"
podman run --name rp-probe-lim --memory 256m --memory-swap 256m $HELPER sh -c 'cat /sys/fs/cgroup/memory.max; head -c 600m /dev/zero | tail >/dev/null; echo "tail exit $?"' 2>&1
res "memory limit: OOM killed (exit 137 above)" "$(podman inspect -f 'oom={{.State.OOMKilled}} exit={{.State.ExitCode}}' rp-probe-lim)"
podman rm -f rp-probe-lim >/dev/null 2>&1
out=$(podman run --rm --pids-limit 50 $HELPER sh -c 'cat /sys/fs/cgroup/pids.max; i=0; while [ $i -lt 100 ]; do sleep 5 & i=$((i+1)); done; echo spawned-all' 2>&1)
res "pids limit" "$(echo "$out" | grep -qiE "can't fork|resource temporarily" && echo enforced || echo "NOT: $out" | head -3)"
