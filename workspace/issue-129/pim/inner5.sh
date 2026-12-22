A=docker.io/library/alpine:3
for c in DAC_OVERRIDE SETUID SETGID FOWNER CHOWN SYS_ADMIN; do
  printf '%-14s ' "$c"; podman run --rm --cap-add=$c --user 1000:1000 $A sh -c 'echo ran-as-$(id -u)' 2>&1 | grep -v '"time"' | grep -E "ran-as|msg|Error" | head -1
done
