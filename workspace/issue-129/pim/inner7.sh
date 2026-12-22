N=rp-cache-net; podman network create $N >/dev/null 2>&1 && echo "network-create: ok" || echo "network-create: FAIL"
podman rm -f rp-srv >/dev/null 2>&1
podman run -d --name rp-srv --network $N docker.io/library/alpine:3 sh -c 'while true; do printf "HTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: close\r\n\r\ncache-ok\n" | nc -l -p 3000 >/dev/null; done' >/dev/null 2>&1; sleep 2
podman run --rm --network $N docker.io/library/alpine:3 sh -c 'wget -qO- -T5 http://rp-srv:3000/' 2>&1 | grep -v '"time"' | tail -1
