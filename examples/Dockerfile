# Thin layer over the default runner image. Add whatever your workflows need.
#   runpool up --dockerfile examples/Dockerfile
# This one also suits jobs that drive external tools (e.g. Atomaton): it adds acl (setfacl), Node 24 and a global npm prefix the runner user can write,
# and rootless podman (see README, "Containers inside jobs").
FROM docker.io/myoung34/github-runner:ubuntu-noble

USER root
# Node comes from the official checksummed tarball, unpacked into /usr/local, so npm's global prefix is
# /usr/local. It is world-traversable, so the other users Atomaton runs tool servers as can execute what
# `runner` installs; a prefix under ~runner would not be. Ubuntu's node (and its libnode/node-acorn, which
# nothing else depends on) is purged so there is a single node.
ARG NODE_VERSION=24.24.0
ARG NODE_SHA256=e18f625c59096773a08eabc889e41a9b44a265478ca3ad36441b66f8216dde17
RUN apt-get update \
 && apt-get install -y --no-install-recommends build-essential pkg-config libssl-dev acl ca-certificates curl xz-utils \
 && apt-get purge -y nodejs \
 && curl -fsSLO "https://nodejs.org/dist/v${NODE_VERSION}/node-v${NODE_VERSION}-linux-x64.tar.xz" \
 && echo "${NODE_SHA256}  node-v${NODE_VERSION}-linux-x64.tar.xz" | sha256sum -c - \
 && tar -xJf "node-v${NODE_VERSION}-linux-x64.tar.xz" -C /usr/local --strip-components=1 --no-same-owner \
 && rm "node-v${NODE_VERSION}-linux-x64.tar.xz" \
 && rm -rf /var/lib/apt/lists/*

# Jobs install tools into /usr/local/bin and /usr/local/lib/node_modules (npm -g) as the non-root `runner`
# user, so both must be writable. (The base image leaves them root-owned.) Not recursive: npm itself stays
# root-owned. This is safe only because the container is single-use.
RUN chown runner /usr/local/bin /usr/local/lib/node_modules

# Rootless podman for jobs (`docker` is a link to it). Run the container with
# `--security-opt label=disable --device /dev/fuse`; without them jobs that use no containers still work.
# Only the non-root `runner` can run containers: podman as root fails inside, even with SYS_ADMIN.
# - newuidmap/newgidmap get file capabilities instead of setuid root: setuid cannot write the id map
#   of a user namespace owned by `runner` when the outer container is itself rootless.
# - subuid/subgid stay within ids 0-65536, all that a rootless outer engine maps into this container,
#   and skip `runner`'s own uid (1001) and gid (121).
# - containers.conf follows quay.io/podman/stable: share the runner's namespaces (inner containers use
#   the runner's network), no cgroups, and bind /proc, which cannot be mounted anew here.
#   https://github.com/containers/image_build/tree/main/podman
# - docker-compose: the base image's script calls `docker compose`, which through the link above finds
#   that script again and never ends. Point it at the compose binary itself.
RUN apt-get update \
 && apt-get install -y --no-install-recommends fuse-overlayfs libcap2-bin \
 && rm -rf /var/lib/apt/lists/* \
 && chmod u-s /usr/bin/newuidmap /usr/bin/newgidmap \
 && setcap cap_setuid+ep /usr/bin/newuidmap \
 && setcap cap_setgid+ep /usr/bin/newgidmap \
 && printf 'runner:1:1000\nrunner:1002:64535\n' > /etc/subuid \
 && printf 'runner:1:120\nrunner:122:65415\n' > /etc/subgid \
 && printf '%s\n' '[containers]' 'netns="host"' 'userns="host"' 'ipcns="host"' 'utsns="host"' \
      'cgroupns="host"' 'cgroups="disabled"' 'log_driver="k8s-file"' 'volumes=["/proc:/proc"]' 'default_sysctls=[]' \
      '[engine]' 'cgroup_manager="cgroupfs"' 'events_logger="file"' 'runtime="crun"' > /etc/containers/containers.conf \
 && printf '%s\n' '[storage]' 'driver="overlay"' \
      '[storage.options.overlay]' 'mount_program="/usr/bin/fuse-overlayfs"' > /etc/containers/storage.conf \
 && echo 'unqualified-search-registries=["docker.io"]' > /etc/containers/registries.conf.d/00-docker-hub.conf \
 && chmod 644 /etc/subuid /etc/subgid /etc/containers/containers.conf /etc/containers/storage.conf \
      /etc/containers/registries.conf.d/00-docker-hub.conf \
 && ln -s /usr/bin/podman /usr/local/bin/docker \
 && ln -sf /usr/libexec/docker/cli-plugins/docker-compose /usr/local/bin/docker-compose
ENV BUILDAH_ISOLATION=chroot

# The base image's entrypoint cannot start from a JIT config: run the runner directly.
USER runner
ENTRYPOINT ["/actions-runner/run.sh"]
