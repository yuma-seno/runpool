# Thin layer over the default runner image. Add whatever your workflows need.
#   runpool up --dockerfile examples/Dockerfile
# This one also suits jobs that drive external tools (e.g. Atomaton): it adds acl (setfacl), Node 24 and a global npm prefix the runner user can write.
FROM myoung34/github-runner:ubuntu-noble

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

# The base image's entrypoint cannot start from a JIT config: run the runner directly.
USER runner
ENTRYPOINT ["/actions-runner/run.sh"]
