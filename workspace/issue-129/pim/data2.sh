A=docker.io/library/alpine:3
podman volume create rp-d8 >/dev/null 2>&1
podman run --rm -v rp-d8:/data --user 1000:1000 --network host $A sh -c 'touch /data/u && echo uid1000-ok' > /tmp/o6 2>&1; echo "[6] uid1000, root-owned /data, no DAC_OVERRIDE: exit=$? $(grep -E 'msg|ok' /tmp/o6 | head -1)"
podman run --rm --cap-add DAC_OVERRIDE -v rp-d8:/data --user 1000:1000 --network host $A sh -c 'touch /data/u2 && echo uid1000-ok' > /tmp/o7 2>&1; echo "[8] uid1000 + DAC_OVERRIDE: exit=$? $(grep -E 'msg|ok' /tmp/o7 | head -1)"
