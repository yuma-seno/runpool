#!/bin/sh
shift 2
echo '== nested podman behind the wall'
timeout 300 podman run --rm --user runner --security-opt label=disable --device /dev/fuse "$@" --entrypoint /bin/bash rp-t-nested -c '
cat /proc/self/uid_map; grep runner /etc/subuid
podman run --rm docker.io/library/alpine:3.22 sh -c "id; wget -T8 -qO- https://api.github.com/zen; echo; nc -z -w5 github.com 22; echo ssh-rc=\$?"
echo inner-rc=$?' 2>&1 | grep -v dbus | tail -30
