A=docker.io/library/alpine:3
echo "-- plain run, default net (no netavark? check):"; podman run --rm $A echo plain-ok 2>&1 | grep -v '"time"' | tail -1
for net in host none; do
  echo "### one container, network=$net: server + client on localhost"
  podman run --rm --network $net $A sh -c '(while true; do printf "HTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: close\r\n\r\ncache-ok\n" | nc -l -p 3000 >/dev/null; done) & sleep 2; wget -qO- -T5 http://127.0.0.1:3000/; echo "client-exit=$?"' 2>&1 | grep -v '"time"' | tail -2
done
echo "### outbound with network=host:"; podman run --rm --network host $A sh -c 'wget -qO- -T10 https://api.github.com/ >/dev/null 2>&1; echo "exit=$?"' 2>&1 | grep -v '"time"' | tail -1
