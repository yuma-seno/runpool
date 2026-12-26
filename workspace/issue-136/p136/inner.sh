set -x
id
podman info --format '{{.Host.Security.Rootless}} {{.Store.GraphDriverName}} {{.Version.Version}}'
cat /proc/self/uid_map
podman run --rm alpine echo run-ok
docker run --rm alpine echo docker-run-ok
mkdir -p /tmp/b && cd /tmp/b && printf 'FROM alpine\nRUN echo built > /x && id\nCMD cat /x\n' > Dockerfile
podman build -t t1 . && podman run --rm t1
docker build -t t2 . && docker run --rm t2
docker run --rm --user 1000:1000 alpine id
docker run --rm -v /tmp/b:/w alpine ls /w
docker run -d --name web alpine sh -c 'while true; do printf "HTTP/1.1 200 OK\r\n\r\nhi\n" | nc -l -p 8099; done'; sleep 3; wget -qO- http://127.0.0.1:8099; docker exec web echo exec-ok; docker rm -f web
docker version --format '{{.Server.APIVersion}}'; echo rc=$?
docker network create n1; echo rc=$?
docker run --rm --network n1 alpine true; echo rc=$?
docker run --rm -p 8098:80 alpine true; echo rc=$?
docker buildx build -t t3 /tmp/b; echo rc=$?
docker compose version; echo rc=$?
sudo podman run --rm alpine echo sudo-ok; echo rc=$?
