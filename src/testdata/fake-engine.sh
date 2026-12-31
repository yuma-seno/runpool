#!/bin/sh
# Stands in for `podman` in tests. It is reached through a symlink, and records what it was
# asked for beside that symlink. Creating `fail-cp` there makes the copy fail.
d=$(dirname "$0")
echo "$1" >>"$d/calls"
printf '%s\n' "$@" >"$d/$1.args"
# A container gets the variables of the call that makes it, so only that call's value counts.
if [ "$1" = run ] || [ "$1" = create ]; then
  printf '%s' "$ACTIONS_RUNNER_INPUT_JITCONFIG" >"$d/jitconfig"
fi
if [ "$1" = cp ]; then
  [ -e "$d/fail-cp" ] && { echo "fake engine: cannot copy" >&2; exit 1; }
  cp -p "$2" "$d/copied"
  printf '%s\n' "${3#*:}" >"$d/copied-to"
fi
