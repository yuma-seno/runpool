podman run --rm docker.io/library/alpine:3 echo inner-ok 2>&1 | grep -v level= | tail -1
