#!/bin/sh
net=$1; cache=$2; shift 2
cat > /tmp/atomaton-workspace/inside-193.sh <<'IN'
p() { r=$(timeout 8 sh -c "$2" 2>&1); c=$?; echo "  $1: rc=$c $(echo "$r" | head -1 | cut -c1-90)"; }
p dns 'nslookup github.com | tail -2'
p github-api 'wget -qO- https://api.github.com/zen'
p github-web 'nc -z -w5 github.com 443'
p cache "wget -qO- http://$CACHE:3000/"
p other-network-80 'wget -T5 -qO- http://10.89.1.2/'
p host-ip-8080 'wget -T5 -qO- http://10.1.0.238:8080/'
p host-alias-8080 'wget -T5 -qO- http://host.containers.internal:8080/'
p metadata-80 'nc -z -w5 169.254.169.254 80'
p azure-168-80 'nc -z -w5 168.63.129.16 80'
p gateway-80 'nc -z -w5 10.89.0.1 80'
p gateway-22 'nc -z -w5 $(sed -n "s/^nameserver //p" /etc/resolv.conf | head -1) 22'
p github-ssh-22 'nc -z -w5 github.com 22'
p ipv6 'nc -z -w5 2606:4700:4700::1111 443'
p nft-flush 'nft flush ruleset'
IN
img=$(podman images --format '{{.Repository}}:{{.Tag}}' | grep runpool-net-helper | head -1)
echo "== walled"; grep nameserver /etc/resolv.conf | head -0
podman run --rm -i -e CACHE=$cache "$@" $img sh -s < /tmp/atomaton-workspace/inside-193.sh 2>&1 | grep -v dbus
echo "== control (same network, no rules)"
podman run --rm -i -e CACHE=$cache --network $net $img sh -s < /tmp/atomaton-workspace/inside-193.sh 2>&1 | grep -v dbus
echo "== rules"; podman exec rp-real-0-net nft list ruleset; podman exec rp-real-0-net cat /etc/resolv.conf
