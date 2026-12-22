A=docker.io/library/alpine:3
podman volume create rp-d7 >/dev/null 2>&1
echo "[5] root writes /data: $(podman run --rm -v rp-d7:/data --network host $A sh -c 'touch /data/r && echo ok' 2>&1 | grep -v level= | tail -1)"
echo "[6] uid1000 writes root-owned /data: $(podman run --rm -v rp-d7:/data --user 1000:1000 --network host $A sh -c 'touch /data/u && echo ok' 2>&1 | grep -v level= | grep -E 'ok|msg' | head -1)"
echo "[7] uid1000 + DAC_OVERRIDE (not granted in this run, see note): skipped"
