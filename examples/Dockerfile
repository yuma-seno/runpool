# Thin layer over the default runner image. Add whatever your workflows need.
#   runpool up --dockerfile examples/Dockerfile
FROM myoung34/github-runner:ubuntu-noble

USER root
RUN apt-get update \
 && apt-get install -y --no-install-recommends build-essential pkg-config libssl-dev \
 && rm -rf /var/lib/apt/lists/*

# The base image's entrypoint cannot start from a JIT config: run the runner directly.
USER runner
ENTRYPOINT ["/actions-runner/run.sh"]
