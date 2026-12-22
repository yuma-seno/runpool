A=docker.io/library/alpine:3
echo "-- inner uid_map (default):"; podman run --rm $A cat /proc/self/uid_map 2>&1 | tail -1
echo "-- --user 1000 exec /bin/true:"; podman run --rm --user 1000:1000 $A /bin/true 2>&1 | grep -v '"time"' | grep msg
echo "-- --user 1000 exec /bin/busybox id:"; podman run --rm --user 1000:1000 $A /bin/busybox id 2>&1 | grep -v '"time"' | tail -1
echo "-- --userns=keep-id --user 1000:1000:"; podman run --rm --userns=keep-id --user 1000:1000 $A sh -c 'id; touch /data 2>/dev/null; echo sh-ok' 2>&1 | grep -v '"time"' | tail -2
echo "-- --userns=keep-id on volume:"; podman volume create rp-d4 >/dev/null; podman run --rm --userns=keep-id -v rp-d4:/data $A sh -c 'chmod 777 /data' 2>&1|tail -1; podman run --rm --userns=keep-id --user 1000:1000 -v rp-d4:/data $A sh -c 'touch /data/u && echo uid1000-write-ok' 2>&1 | grep -v '"time"' | tail -2
