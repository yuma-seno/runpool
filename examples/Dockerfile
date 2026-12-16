# Thin layer over the default runner image. Add whatever your workflows need.
#   runpool up --dockerfile examples/Dockerfile
# This one also suits jobs that drive external tools (e.g. Atomaton): it adds acl (setfacl) and npm.
FROM myoung34/github-runner:ubuntu-noble

USER root
# `npm` is Ubuntu's own package and depends on Ubuntu's `nodejs`. The base image installs its node from
# that same archive, so no second node results; re-check `command -v -a node` if you change the base.
RUN apt-get update \
 && apt-get install -y --no-install-recommends build-essential pkg-config libssl-dev acl npm \
 && rm -rf /var/lib/apt/lists/*

# Jobs install tools into /usr/local/bin as the non-root `runner` user, so it must be writable.
# (The base image leaves it root-owned.) This is safe only because the container is single-use.
RUN chown runner /usr/local/bin

# The base image's entrypoint cannot start from a JIT config: run the runner directly.
USER runner
ENTRYPOINT ["/actions-runner/run.sh"]
