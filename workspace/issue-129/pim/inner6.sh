A=docker.io/library/alpine:3
podman volume create rp-d5 >/dev/null
echo "-- root (default image user) writes /data:"; podman run --rm -v rp-d5:/data $A sh -c 'touch /data/r && echo root-write-ok; ls -ln /data | tail -1' 2>&1 | grep -v '"time"' | tail -2
echo "-- uid 1000, no extra cap, root-owned volume:"; podman run --rm -v rp-d5:/data --user 1000:1000 $A sh -c 'touch /data/u && echo uid1000-write-ok' 2>&1 | grep -E "ok|msg|Error" | grep -v '"time"' | head -1
echo "-- uid 1000 + DAC_OVERRIDE, root-owned volume:"; podman run --rm --cap-add=DAC_OVERRIDE -v rp-d5:/data --user 1000:1000 $A sh -c 'touch /data/u2 && echo uid1000-dacoverride-write-ok; ls -ln /data | tail -1' 2>&1 | grep -E "ok|msg|Error|-rw" | grep -v '"time"' | head -2
echo "-- uid 1000 + DAC_OVERRIDE, runner-owned volume:"; podman volume create rp-d6 >/dev/null; podman run --rm --cap-add=DAC_OVERRIDE -v rp-d6:/data --user 1000:1000 $A sh -c 'touch /data/u && echo uid1000-owned-volume-ok' 2>&1 | grep -E "ok|msg|Error" | head -1
