A=docker.io/library/alpine:3
echo "[1] inner run, host net: $(podman run --rm --network host $A echo ok 2>&1 | grep -v level= | tail -1)"
echo "[2] pod (host net) create: $(podman pod create --name rp --network host 2>&1 | grep -v level= | tail -1)"
podman run -d --pod rp --name rp-srv $A sh -c 'while true; do printf "HTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: close\r\n\r\ncache-ok\n" | nc -l -p 3000 >/dev/null; done' 2>&1 | grep -v level= | tail -1
sleep 3
echo "[3] runner-like client via localhost in pod: $(podman run --rm --pod rp $A wget -qO- -T5 http://127.0.0.1:3000/ 2>&1 | grep -v level= | tail -1)"
echo "[4] outbound https://api.github.com from pod: $(podman run --rm --pod rp $A sh -c 'wget -qO- -T10 https://api.github.com/ >/dev/null 2>&1; echo exit=$?' 2>&1 | grep -v level= | tail -1)"
podman pod rm -f rp >/dev/null 2>&1
