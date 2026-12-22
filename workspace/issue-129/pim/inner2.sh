N=rp-cache-net; podman network create $N >/dev/null 2>&1
echo "== server (nc loop) on $N:"
podman rm -f rp-srv >/dev/null 2>&1
podman run -d --name rp-srv --network $N docker.io/library/alpine:3 sh -c 'while true; do printf "HTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: close\r\n\r\ncache-ok\n" | nc -l -p 3000 >/dev/null; done' >/dev/null 2>&1
sleep 2
echo "== client:"
podman run --rm --network $N docker.io/library/alpine:3 sh -c 'wget -qO- -T5 http://rp-srv:3000/ ; echo "client-exit=$?"' 2>&1 | tail -3
echo "== uid 1000 /data:"
podman volume create rp-data3 >/dev/null
podman run --rm -v rp-data3:/data --user 1000:1000 docker.io/library/alpine:3 sh -c 'id; touch /data/u && echo "uid1000 write: ok"' 2>&1 | grep -v '"time"' | tail -3
podman rm -f rp-srv >/dev/null 2>&1
