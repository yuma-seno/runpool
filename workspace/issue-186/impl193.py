def sub(p, old, new, count=1):
    s = open(p).read()
    assert s.count(old) == count, (p, old, s.count(old))
    open(p, 'w').write(s.replace(old, new))
def cut(p, start, end, new):
    s = open(p).read()
    a = s.index(start); b = s.index(end)
    open(p, 'w').write(s[:a] + new + s[b:])

# ---- wall.rs
p = 'src/wall.rs'
cut(p, "use std::net", "#[cfg(test)]\nmod tests {", '''use crate::engine::{Engine, POOL_LABEL};
use crate::pool::slug;
use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use std::net::{IpAddr, Ipv4Addr, SocketAddrV4, UdpSocket};

/// The helper's image. The base is pinned by digest (the multi-arch index), so a rebuild
/// cannot bring in another nft behind our back.
const CONTAINERFILE: &str = "FROM docker.io/library/alpine:3.22.8@sha256:49340b346798875b5592e5d420241f2f9cfba5f47e62ebb1446a1b34734e898f
RUN apk add --no-cache nftables
";

/// Every IPv4 destination that is not the public internet, plus 168.63.129.16: Azure's host
/// endpoint looks public and answers on port 80.
const INWARD: &str = "0.0.0.0/8, 10.0.0.0/8, 100.64.0.0/10, 127.0.0.0/8, 169.254.0.0/16, \\
                      172.16.0.0/12, 192.0.0.0/24, 192.168.0.0/16, 198.18.0.0/15, 224.0.0.0/3, \\
                      168.63.129.16";

/// The network of one repository's runners and cache server.
pub fn network_name(pool: &str) -> String {
    format!("runpool-net-{}", slug(pool))
}

/// The nft ruleset of a runner's namespace: what it may send, and nothing else.
pub fn rules(resolvers: &[Ipv4Addr], cache: Option<SocketAddrV4>, host: &[Ipv4Addr]) -> String {
    // nft refuses an empty set, so a line with no address is left out.
    let set = |a: &[Ipv4Addr]| {
        let a: Vec<String> = a.iter().map(Ipv4Addr::to_string).collect();
        (!a.is_empty()).then(|| format!("{{ {} }}", a.join(", ")))
    };
    let mut lines = vec![
        "type filter hook output priority 0; policy drop;".to_string(),
        "oif lo accept".into(),
        "ct state established,related accept".into(),
        // Rejected rather than dropped, so that a client falls back to IPv4 at once.
        "meta nfproto ipv6 reject".into(),
    ];
    // The resolver and the cache are private addresses: they go before the rejections.
    if let Some(r) = set(resolvers) {
        lines.push(format!("ip daddr {r} udp dport 53 accept"));
        lines.push(format!("ip daddr {r} tcp dport 53 accept"));
    }
    if let Some(c) = cache {
        lines.push(format!("ip daddr {} tcp dport {} accept", c.ip(), c.port()));
    }
    // Apart from INWARD: nft refuses a set whose elements overlap.
    if let Some(h) = set(host) {
        lines.push(format!("ip daddr {h} reject"));
    }
    lines.push(format!("ip daddr {{ {INWARD} }} reject"));
    lines.push("tcp dport { 80, 443 } accept".into());
    format!(
        "table inet runpool {{\\n  chain out {{\\n    {}\\n  }}\\n}}\\n",
        lines.join("\\n    ")
    )
}

/// The wall around one runner: the running helper whose namespaces the runner joins.
#[derive(Debug)]
pub struct Wall {
    helper: String,
}

impl Wall {
    /// Start the helper of `runner` and confirm its rules are in place. `cache` is the
    /// container name and port of the pool's cache server. On any error no helper remains.
    pub async fn raise(
        engine: &Engine,
        runner: &str,
        pool: &str,
        cache: Option<(&str, u16)>,
    ) -> Result<Self> {
        let image = helper_image(engine).await?;
        let network = network_name(pool);
        engine.ensure_network(&network).await?;
        let cache = match cache {
            Some((name, port)) => address(engine, name, &network)
                .await
                .map(|ip| (name, SocketAddrV4::new(ip, port))),
            None => None,
        };
        let host = host_addresses(engine, &image).await?;

        let wall = Self {
            helper: format!("{runner}-net"),
        };
        let label = format!("{POOL_LABEL}={pool}");
        let add_host = cache.map(|(name, at)| format!("{name}:{}", at.ip()));
        let mut run = vec![
            "run",
            "-d",
            "--rm",
            "--name",
            &wall.helper,
            "--label",
            &label,
            "--network",
            &network,
            "--userns=nomap",
            "--cap-drop",
            "all",
            "--cap-add",
            "NET_ADMIN",
        ];
        // The runner shares the helper's /etc/hosts, and finds its cache there.
        if let Some(h) = &add_host {
            run.extend(["--add-host", h]);
        }
        run.extend([image.as_str(), "sleep", "infinity"]);
        let up = match engine.stdout(&run, None).await {
            Ok(_) => wall.load(engine, cache.map(|c| c.1), &host).await,
            Err(e) => Err(e),
        };
        match up {
            Ok(()) => Ok(wall),
            Err(e) => {
                wall.remove(engine).await;
                Err(e.context("the network rules are not in place, so no runner is started"))
            }
        }
    }

    async fn load(
        &self,
        engine: &Engine,
        cache: Option<SocketAddrV4>,
        host: &[Ipv4Addr],
    ) -> Result<()> {
        let h = self.helper.as_str();
        let resolv = engine
            .stdout(&["exec", h, "cat", "/etc/resolv.conf"], None)
            .await?;
        let resolvers = nameservers(&resolv);
        if resolvers.is_empty() {
            bail!("the container has no IPv4 nameserver: {resolv:?}");
        }
        let rules = rules(&resolvers, cache, host);
        engine
            .stdout(&["exec", "-i", h, "nft", "-f", "-"], Some(&rules))
            .await?;
        let loaded = engine
            .stdout(&["exec", h, "nft", "list", "ruleset"], None)
            .await?;
        if !(loaded.contains("hook output") && loaded.contains("policy drop")) {
            bail!("nft does not list the rules it was given");
        }
        Ok(())
    }

    /// The `run` arguments that put a runner behind this wall: in the helper's network and user
    /// namespaces, without the capabilities that could change or bypass the rules.
    pub fn runner_args(&self) -> Vec<String> {
        vec![
            "--network".into(),
            format!("container:{}", self.helper),
            format!("--userns=container:{}", self.helper),
            "--cap-drop".into(),
            "NET_ADMIN".into(),
            "--cap-drop".into(),
            "NET_RAW".into(),
        ]
    }

    pub async fn remove(self, engine: &Engine) {
        // `--depend`: a runner still being removed would otherwise keep the helper alive.
        let args = ["rm", "-f", "-t0", "--depend", "--ignore", &self.helper];
        if let Err(e) = engine.stdout(&args, None).await {
            tracing::warn!(helper = %self.helper, error = %e, "could not remove the helper");
        }
    }
}

/// The helper image's tag, built here first when it is not there yet.
async fn helper_image(engine: &Engine) -> Result<String> {
    let hash = Sha256::digest(CONTAINERFILE);
    let tag = format!("runpool-net-helper:{:02x}{:02x}{:02x}{:02x}", hash[0], hash[1], hash[2], hash[3]);
    if engine.stdout(&["image", "exists", &tag], None).await.is_err() {
        tracing::info!(%tag, "building the network helper image");
        engine
            .stdout(&["build", "-t", &tag, "-"], Some(CONTAINERFILE))
            .await
            .context("cannot build the network helper image")?;
    }
    Ok(tag)
}

/// The cache server's address on `network`. Without one the runner goes on without a cache,
/// which costs speed only.
async fn address(engine: &Engine, container: &str, network: &str) -> Option<Ipv4Addr> {
    let format = format!("{{{{(index .NetworkSettings.Networks \\"{network}\\").IPAddress}}}}");
    let found = engine
        .stdout(&["inspect", "-f", &format, container], None)
        .await
        .and_then(|out| out.trim().parse().context("no address"));
    found
        .inspect_err(|e| tracing::warn!(%container, error = %e, "cache server has no address"))
        .ok()
}

/// The host's own addresses, which the runner must not reach even when they are public.
async fn host_addresses(engine: &Engine, image: &str) -> Result<Vec<Ipv4Addr>> {
    let args = [
        "run", "--rm", "--network", "host", "--cap-drop", "all", image, "ip", "-o", "-4", "addr",
        "show",
    ];
    let listed = engine
        .stdout(&args, None)
        .await
        .context("cannot list the host's addresses")?;
    let mut found: Vec<Ipv4Addr> = listed
        .lines()
        .filter_map(|l| {
            let mut words = l.split_whitespace();
            words.find(|w| *w == "inet")?;
            words.next()?.split('/').next()?.parse().ok()
        })
        .collect();
    // Under `podman machine` the engine's host is a VM; this adds the address of the machine
    // runpool itself runs on. Connecting a UDP socket sends nothing.
    let outbound = UdpSocket::bind("0.0.0.0:0").and_then(|s| {
        s.connect("1.1.1.1:53")?;
        s.local_addr()
    });
    if let Ok(IpAddr::V4(a)) = outbound.map(|a| a.ip()) {
        found.push(a);
    }
    found.sort();
    found.dedup();
    Ok(found)
}

fn nameservers(resolv_conf: &str) -> Vec<Ipv4Addr> {
    resolv_conf
        .lines()
        .filter_map(|l| l.strip_prefix("nameserver"))
        .filter_map(|a| a.trim().parse().ok())
        .collect()
}

''')

# ---- pool.rs
p = 'src/pool.rs'
sub(p, "fn rand_suffix() -> String {", '''/// A name for `pool` in engine object names and folders that no other pool shares: `sanitize`
/// alone reads `a-b/c` and `a/b-c` the same. Short enough that a prefixed container name is
/// still a DNS label.
pub fn slug(pool: &str) -> String {
    let hash = Sha256::digest(pool);
    let mut readable = sanitize(pool);
    readable.truncate(40);
    format!(
        "{readable}-{:02x}{:02x}{:02x}{:02x}",
        hash[0], hash[1], hash[2], hash[3]
    )
}

fn rand_suffix() -> String {''')
sub(p, "use crate::state::State;\n", "use crate::state::State;\nuse crate::wall::Wall;\n")
sub(p, "use anyhow::{anyhow, Result};\n", "use anyhow::{anyhow, Result};\nuse sha2::{Digest, Sha256};\n")
sub(p, '''    /// `run` arguments and command of a runner: with a running cache server it joins the shared
    /// network and starts through the script that points it at the server.''', '''    /// `run` arguments and command of a runner: with a running cache server it starts through
    /// the script that points it at the server, and a `custom` one joins the server's network
    /// (a `strict` one gets its network from its [`Wall`]).''')
sub(p, '''        if !args
            .iter()
            .any(|a| a == "--network" || a.starts_with("--network="))
        {
            args.extend(["--network".to_string(), crate::cache::NETWORK.to_string()]);
        }''', '''        let has_network = args
            .iter()
            .any(|a| a == "--network" || a.starts_with("--network="));
        if !self.cfg.is_strict() && !has_network {
            let network = crate::wall::network_name(&self.cfg.display_name());
            args.extend(["--network".to_string(), network]);
        }''')

sub(p, '''        crate::isolation::ensure_private(&self.cfg, &self.engine, &self.gh).await?;
''', '''        // Raised before anything is registered: without its rules there is no runner.
        let wall = if self.cfg.is_strict() {
            let pool = self.cfg.display_name();
            let cache = runner_cache(&self.cfg, self.cache_up.load(Ordering::Relaxed))
                .map(|c| (crate::cache::container_name(&pool), c.port));
            let cache = cache.as_ref().map(|(name, port)| (name.as_str(), *port));
            Some(Wall::raise(&self.engine, &name, &pool, cache).await?)
        } else {
            None
        };
        let outcome = self.run_runner(slot, rx, &name, wall.as_ref()).await;
        if let Some(wall) = wall {
            wall.remove(&self.engine).await;
        }
        outcome
    }

    /// Register a runner, run its container until it ends, and drop the registration.
    async fn run_runner(
        &self,
        slot: usize,
        rx: &mut watch::Receiver<u8>,
        name: &str,
        wall: Option<&Wall>,
    ) -> Result<Outcome> {
        crate::isolation::ensure_private(&self.cfg, &self.engine, &self.gh).await?;
''')
sub(p, ".generate_jit(&name, ", ".generate_jit(name, ")
sub(p, '''        let (run_args, command) = self.runner_args();
''', '''        let (mut run_args, command) = self.runner_args();
        if let Some(wall) = wall {
            run_args.extend(wall.runner_args());
        }
''')
sub(p, '''            &name,
            &c.display_name(),''', '''            name,
            &c.display_name(),''')
sub(p, "self.engine.stop(&name).await;", "self.engine.stop(name).await;", 2)

# test stubs: the helper pool test for the network of a strict repository without a cache
sub(p, '''    #[cfg(unix)]
    #[tokio::test]
    async fn a_strict_runner_reaches_its_own_repositorys_cache() {''', '''    #[cfg(unix)]
    #[tokio::test]
    async fn a_strict_runner_without_a_cache_still_gets_its_network_made() {
        let job = OneJob::run("", false, None).await;
        let network = crate::wall::network_name("a/b");
        let made = job.at("network", |c| c == format!("network create {network}"));
        assert!(made < job.helper(), "{:#?}", job.calls);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_missing_helper_image_is_built_before_the_helper_starts() {
        let job = OneJob::run("", false, Some("no-image")).await;
        let built = job.at("build", |c| c.starts_with("build -t runpool-net-helper:"));
        assert!(built < job.helper(), "{:#?}", job.calls);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_strict_runner_reaches_its_own_repositorys_cache() {''')

sub('tests/fake-engine.sh', "inspect*) echo 10.89.0.2 ;;\n", '''inspect*) echo 10.89.0.2 ;;
"network inspect"*) exit 1 ;;
"image exists"*) [ ! -e "$d/no-image" ] || exit 1 ;;
''')
sub('tests/fake-engine.sh', '''# `drop-rules` there makes loading the rules fail, or succeed without leaving them behind.''', '''# `drop-rules` there makes loading the rules fail, or succeed without leaving them behind,
# and `no-image` says the helper image is not built yet. No network exists beforehand.''')

# ---- engine.rs
p = 'src/engine.rs'
sub(p, '''    pub fn rootless(&self) -> Option<bool> {''', '''    /// Run one engine command and collect its output, whatever its exit status.
    pub async fn output(&self, args: &[&str]) -> Result<std::process::Output> {
        Ok(tokio_command(&self.bin)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await?)
    }

    /// Run one engine command, feeding it `input`; its stdout, or an error with its stderr.
    pub async fn stdout(&self, args: &[&str], input: Option<&str>) -> Result<String> {
        let mut cmd = tokio_command(&self.bin);
        cmd.args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        if input.is_some() {
            cmd.stdin(Stdio::piped());
        }
        let what = || format!("`{} {}`", self.bin, args.join(" "));
        let mut child = cmd.spawn().with_context(what)?;
        if let (Some(mut stdin), Some(input)) = (child.stdin.take(), input) {
            // A command that exits without reading says why in its status and stderr.
            let _ = stdin.write_all(input.as_bytes()).await;
        }
        let out = child.wait_with_output().await.with_context(what)?;
        if !out.status.success() {
            bail!(
                "{} failed ({}): {}",
                what(),
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    pub fn rootless(&self) -> Option<bool> {''')
sub(p, "use std::time::Duration;\nuse tokio::process::Child;\n", "use std::time::Duration;\nuse tokio::io::AsyncWriteExt;\nuse tokio::process::Child;\n")
sub(p, '''        let _ = tokio_command(&self.bin)
            .arg("rm")
            .arg("-f")
            .args(&ids)''', '''        // A runner depends on its helper's namespaces, and Podman then removes the helper only
        // together with it (`--depend`), after which the runner's own id is gone (`--ignore`).
        let depend: &[&str] = match self.bin.as_str() {
            "podman" => &["--depend", "--ignore"],
            _ => &[],
        };
        let _ = tokio_command(&self.bin)
            .arg("rm")
            .arg("-f")
            .args(depend)
            .args(&ids)''')

# ---- cache.rs
p = 'src/cache.rs'
sub(p, '''//! The Actions cache server container that runs beside a pool, on a network its runners join.
//! Runners reach it by container name, so no host-gateway address is involved.''', '''//! The Actions cache server container that runs beside a pool, on the pool's own network.
//! Runners reach it by container name, so no host-gateway address is involved.''')
sub(p, '''/// The network shared by every cache server and the runners that use it.
pub const NETWORK: &str = "runpool-cache";

''', '')
sub(p, "use crate::pool::sanitize;\n", "use crate::pool::slug;\nuse crate::wall::network_name;\n")
sub(p, 'format!("runpool-cache-{}", sanitize(pool))', 'format!("runpool-cache-{}", slug(pool))')
sub(p, '.unwrap_or_else(|| state_dir.join("cache").join(sanitize(pool)))', '.unwrap_or_else(|| state_dir.join("cache").join(slug(pool)))')
sub(p, "        NETWORK.into(),\n", "        network_name(pool),\n")
cut(p, "    async fn quiet(", "    /// Start the pool's cache server", '''    pub async fn ensure_network(&self, network: &str) -> Result<()> {
        let inspect = ["network", "inspect", network];
        if self.output(&inspect).await?.status.success() {
            return Ok(());
        }
        let out = self.output(&["network", "create", network]).await?;
        // Slots start concurrently: another may have created it between our inspect and create.
        let exists_now = !out.status.success() && self.output(&inspect).await?.status.success();
        if !network_ready(out.status.success(), exists_now) {
            bail!(
                "cannot create network {network}: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(())
    }

''')
sub(p, '''    /// Start the pool's cache server, replacing a leftover container of the same name.''', '''    /// Start the pool's cache server, replacing any leftover one of this pool.''')
sub(p, '''        self.ensure_network().await?;
        let name = container_name(pool);
        let _ = self.quiet(&["rm", "-f", &name]).await;
''', '''        self.ensure_network(&network_name(pool)).await?;
        let name = container_name(pool);
        // By prefix and pool label, so that a server left under an earlier name goes too.
        self.remove_by_prefix("runpool-cache-", pool).await;
''')
sub(p, 'let _ = self.quiet(&["rm", "-f", &container_name(pool)]).await;', 'let _ = self.output(&["rm", "-f", &container_name(pool)]).await;')

# ---- examples
p = 'examples/Dockerfile'
sub(p, 'runner:1002:64535', 'runner:1002:64534')
sub(p, 'runner:122:65415', 'runner:122:65414')
sub(p, 'ids 0-65536,', 'ids 0-65535,')
