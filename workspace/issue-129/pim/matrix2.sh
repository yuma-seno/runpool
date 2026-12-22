echo "inner-default: $(podman run --rm docker.io/library/alpine:3 echo inner-ok 2>&1 | grep -v level= | tail -1)"
echo "inner-host-net: $(podman run --rm --network host docker.io/library/alpine:3 echo inner-host-ok 2>&1 | grep -v level= | tail -1)"
