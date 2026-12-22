set -u
N=rp-cache-net; podman network create $N >/dev/null 2>&1; echo "network create exit=$?"
podman image exists docker.io/library/alpine:3 || podman pull -q docker.io/library/alpine:3 >/dev/null 2>&1
echo "== network:"; podman network inspect $N --format '{{.Name}} driver={{.Driver}} dns={{.DNSEnabled}}' 2>&1
echo "== server (stands in for the cache server, named rp-srv) on $N:"
podman rm -f rp-srv >/dev/null 2>&1
podman run -d --name rp-srv --network $N docker.io/library/alpine:3 sh -c 'while true; do echo ok | nc -l -p 3000 >/dev/null 2>&1 || sleep 1; done' 2>&1 | tail -2
sleep 2
echo "== runner-like client resolves by name and connects:"
podman run --rm --network $N docker.io/library/alpine:3 sh -c 'getent hosts rp-srv && wget -qO- -T5 http://rp-srv:3000/ ; echo "client-exit=$?"' 2>&1 | tail -4
echo "== /data as root (image default) on a volume:"
podman volume create rp-data >/dev/null
podman run --rm -v rp-data:/data docker.io/library/alpine:3 sh -c 'id -u; touch /data/r && echo "root write: ok"; ls -ln /data' 2>&1 | tail -3
echo "== /data as uid 1000 on the same volume (root-owned dir):"
podman run --rm -v rp-data:/data --user 1000:1000 docker.io/library/alpine:3 sh -c 'touch /data/u && echo "uid1000 write: ok" || echo "uid1000 write: DENIED"' 2>&1 | tail -2
echo "== /data as uid 1000 on a fresh volume chowned at start:"
podman volume create rp-data2 >/dev/null
podman run --rm -v rp-data2:/data docker.io/library/alpine:3 sh -c 'chown 1000:1000 /data' 2>&1 | tail -1
podman run --rm -v rp-data2:/data --user 1000:1000 docker.io/library/alpine:3 sh -c 'touch /data/u && echo "uid1000 write after chown: ok"' 2>&1 | tail -2
podman rm -f rp-srv >/dev/null 2>&1
