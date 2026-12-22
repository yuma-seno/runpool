FROM docker.io/library/alpine:3
RUN apk add --no-cache podman fuse-overlayfs netavark aardvark-dns slirp4netns passt nftables iptables shadow-uidmap ca-certificates
RUN printf "root:100000:65536\n" >> /etc/subuid && printf "root:100000:65536\n" >> /etc/subgid
RUN adduser -D -u 1000 runner && printf 'runner:100000:65536\n' >> /etc/subuid && printf 'runner:100000:65536\n' >> /etc/subgid
COPY containers.conf /etc/containers/containers.conf
