# #193 engineer: after the tests-only PR, implement
Design:
- src/wall.rs: network_name(pool)= runpool-net-<sanitize>-<8 hex sha256(pool)>; use same slug for cache container_name and default data_dir (sanitize() collides a-b/c vs a/b-c). (cache.rs test asserts old name -> update.)
- Pool::run_once: wall up BEFORE ensure_private/generate_jit; remove helper (`rm -f -t0`) on every exit. Cache IP via `inspect` (none -> run uncached, warn).
- helper: run -d --rm --name <runner>-net --label runpool.pool=.. --network <net> --userns=nomap --cap-drop all --cap-add NET_ADMIN [--add-host cache:ip] IMG sleep infinity
- resolvers = IPv4 nameservers from `exec helper cat /etc/resolv.conf` (none -> error). host addrs = `run --rm --network host --cap-drop all IMG ip -o -4 addr show` + std UdpSocket connect(1.1.1.1:53).local_addr() (Windows side).
- load `exec -i helper nft -f -`, verify `nft list ruleset` has "hook output" + "policy drop". reject for ipv6. Host addrs in separate rule (nft set overlap). No empty sets.
- image: embedded Containerfile, FROM docker.io/library/alpine:3.22.8@sha256:49340b346798875b5592e5d420241f2f9cfba5f47e62ebb1446a1b34734e898f + apk add nftables; tag by hash; build lazily if `image exists` fails.
- remove_by_prefix: podman `rm -f --depend --ignore` (plain rm -f of helper with dependents fails; verified).
- examples/Dockerfile: 64535->64534, 65415->65414 (nomap ids 0..65535, verified uid_map).
- README + cache.rs: drop runpool-cache.
Verified here (podman 5.7): aardvark can't start -> pre-create network with --disable-dns; resolv.conf then has 169.254.1.1 and 168.63.129.16; `--network host` shows real host addrs; --add-host on helper is visible in the joined runner; index digest above.
Then real-podman check: github + cache reachable, host/other network not; put result in PR.
After review 1 (tests PR #198): tests now also cover container_name/data_dir a-b/c vs a/b-c and run_args network. Stubs return "" with cfg_attr allow(dead_code) (remove both). On upgrade the cache container/dir names change: remove the old `runpool-cache-<sanitize>` container (it has --restart unless-stopped) and mention the orphaned data dir in PR.
