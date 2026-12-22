A=docker.io/library/alpine:3
for o in "" "--cap-add=ALL" "--security-opt seccomp=unconfined" "--cap-add=ALL --security-opt seccomp=unconfined --security-opt label=disable" "--privileged"; do
  printf '%-75s ' "[$o]"; podman run --rm $o --user 1000:1000 $A sh -c 'echo ran-as-$(id -u)' 2>&1 | grep -v '"time"' | grep -E "ran-as|msg|Error" | head -1
done
echo "-- image file mode:"; podman run --rm $A sh -c 'ls -ln /bin/busybox /bin/sh'
