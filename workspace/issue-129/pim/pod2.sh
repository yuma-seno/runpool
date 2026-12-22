A=docker.io/library/alpine:3
for net in host none; do
  echo "### pod network=$net"
  podman pod rm -f rp >/dev/null 2>&1
  podman pod create --name rp --network $net 2>&1 | grep -v '"time"' | tail -1
  podman run -d --pod rp --name rp-srv $A sh -c 'while true; do printf "HTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: close\r\n\r\ncache-ok\n" | nc -l -p 3000 >/dev/null; done' 2>&1 | tail -1
  sleep 3
  echo "-- runner-like client via localhost, same pod:"
  podman run --rm --pod rp $A sh -c 'wget -qO- -T5 http://127.0.0.1:3000/' 2>&1 | grep -v '"time"' | tail -1
  echo "-- outbound api.github.com:"
  podman run --rm --pod rp $A sh -c 'wget -qO- -T10 https://api.github.com/ >/dev/null 2>&1; echo "exit=$?"' 2>&1 | tail -1
done
podman pod rm -f rp >/dev/null 2>&1
