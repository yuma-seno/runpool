podman run --rm --network host docker.io/library/alpine:3 echo inner-ok > /tmp/m1 2>&1; echo "inner-run: exit=$? $(grep -E 'ok|rror' /tmp/m1 | tail -1)"
