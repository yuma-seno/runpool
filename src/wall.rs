//! The network wall around a `strict` runner: a helper container owns the network namespace,
//! loads nft rules into it, and the runner joins it without the capability to change them.

use crate::engine::{Engine, POOL_LABEL};
use crate::pool::slug;
use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, SocketAddrV4, UdpSocket};

/// The helper's image. The base is pinned by digest (the multi-arch index), so a rebuild
/// cannot bring in another nft behind our back.
const CONTAINERFILE: &str = "FROM docker.io/library/alpine:3.22.8@sha256:49340b346798875b5592e5d420241f2f9cfba5f47e62ebb1446a1b34734e898f
RUN apk add --no-cache nftables
";

/// Every IPv4 destination that is not the public internet, plus 168.63.129.16: Azure's host
/// endpoint looks public and answers on port 80.
const INWARD: &str = "0.0.0.0/8, 10.0.0.0/8, 100.64.0.0/10, 127.0.0.0/8, 169.254.0.0/16, \
                      172.16.0.0/12, 192.0.0.0/24, 192.168.0.0/16, 198.18.0.0/15, 224.0.0.0/3, \
                      168.63.129.16";

/// The network of one repository's runners and cache server.
pub fn network_name(pool: &str) -> String {
    format!("runpool-net-{}", slug(pool))
}

/// The nft ruleset of a runner's namespace: what it may send, and nothing else.
pub fn rules(
    resolvers: &[Ipv4Addr],
    cache: Option<SocketAddrV4>,
    host: &[Ipv4Addr],
    extra_ports: &[std::num::NonZeroU16],
) -> String {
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
    let mut ports = BTreeSet::from([80u16, 443]);
    ports.extend(extra_ports.iter().map(|p| p.get()));
    let ports: Vec<String> = ports.into_iter().map(|p| p.to_string()).collect();
    lines.push(format!("tcp dport {{ {} }} accept", ports.join(", ")));
    format!(
        "table inet runpool {{\n  chain out {{\n    {}\n  }}\n}}\n",
        lines.join("\n    ")
    )
}

/// The wall around one runner: the running helper whose namespaces the runner joins.
#[derive(Debug)]
pub struct Wall {
    helper: String,
    image: String,
}

impl Wall {
    /// Start the helper of `runner` and confirm its rules are in place. `cache` is the
    /// container name and port of the pool's cache server. On any error no helper remains.
    pub async fn raise(
        engine: &Engine,
        runner: &str,
        pool: &str,
        cache: Option<(&str, u16)>,
        extra_ports: &[std::num::NonZeroU16],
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
            image: image.clone(),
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
            Ok(_) => {
                wall.load(engine, cache.map(|c| c.1), &host, extra_ports)
                    .await
            }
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

    /// The helper's image, which also serves to try out a runner's limits.
    pub fn image(&self) -> &str {
        &self.image
    }

    async fn load(
        &self,
        engine: &Engine,
        cache: Option<SocketAddrV4>,
        host: &[Ipv4Addr],
        extra_ports: &[std::num::NonZeroU16],
    ) -> Result<()> {
        let h = self.helper.as_str();
        let resolv = engine
            .stdout(&["exec", h, "cat", "/etc/resolv.conf"], None)
            .await?;
        let resolvers = nameservers(&resolv);
        if resolvers.is_empty() {
            bail!("the container has no IPv4 nameserver: {resolv:?}");
        }
        let rules = rules(&resolvers, cache, host, extra_ports);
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
    let tag = format!(
        "runpool-net-helper:{:02x}{:02x}{:02x}{:02x}",
        hash[0], hash[1], hash[2], hash[3]
    );
    if engine
        .stdout(&["image", "exists", &tag], None)
        .await
        .is_err()
    {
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
    let format = format!("{{{{(index .NetworkSettings.Networks \"{network}\").IPAddress}}}}");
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
        "run",
        "--rm",
        "--network",
        "host",
        "--cap-drop",
        "all",
        image,
        "ip",
        "-o",
        "-4",
        "addr",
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroU16;

    const RESOLVER: Ipv4Addr = Ipv4Addr::new(10, 89, 0, 1);
    const PUBLIC_HOST: Ipv4Addr = Ipv4Addr::new(203, 0, 113, 7);
    const WEB: &str = "tcp dport { 80, 443 } accept";
    const INWARD_RANGES: &[&str] = &[
        "0.0.0.0/8",
        "10.0.0.0/8",
        "100.64.0.0/10",
        "127.0.0.0/8",
        "169.254.0.0/16",
        "172.16.0.0/12",
        "192.0.0.0/24",
        "192.168.0.0/16",
        "198.18.0.0/15",
        "224.0.0.0/3",
        // Azure's host endpoint: a public-looking address that answers on port 80.
        "168.63.129.16",
    ];

    fn ports(raw: &[u16]) -> Vec<NonZeroU16> {
        raw.iter().map(|&p| NonZeroU16::new(p).unwrap()).collect()
    }

    fn cache() -> SocketAddrV4 {
        "10.89.0.2:3000".parse().unwrap()
    }

    fn full() -> String {
        rules(&[RESOLVER], Some(cache()), &[PUBLIC_HOST], &[])
    }

    fn accepted_lines(rules: &str) -> Vec<&str> {
        let mut lines: Vec<&str> = rules
            .lines()
            .map(str::trim)
            .filter(|l| l.ends_with("accept") && !l.contains("policy"))
            .collect();
        lines.sort_unstable();
        lines
    }

    /// Where the first line containing every one of `parts` is: nft takes the first match, so
    /// the order of the lines is part of what the rules allow.
    fn line(rules: &str, parts: &[&str]) -> usize {
        rules
            .lines()
            .position(|l| parts.iter().all(|p| l.contains(p)))
            .unwrap_or_else(|| panic!("no line with {parts:?} in:\n{rules}"))
    }

    #[test]
    fn what_is_not_allowed_is_dropped() {
        let r = full();
        line(&r, &["hook output", "policy drop"]);
    }

    #[test]
    fn only_these_are_accepted() {
        let r = full();
        let mut expected = vec![
            "oif lo accept",
            "ct state established,related accept",
            "ip daddr { 10.89.0.1 } udp dport 53 accept",
            "ip daddr { 10.89.0.1 } tcp dport 53 accept",
            "ip daddr 10.89.0.2 tcp dport 3000 accept",
            WEB,
        ];
        expected.sort_unstable();
        assert_eq!(accepted_lines(&r), expected, "{r}");
    }

    #[test]
    fn extra_egress_ports_are_sorted_and_deduplicated_with_web_ports() {
        let extra = ports(&[5432, 3306, 443, 5432]);
        let r = rules(&[RESOLVER], Some(cache()), &[PUBLIC_HOST], &extra);
        let mut expected = vec![
            "oif lo accept",
            "ct state established,related accept",
            "ip daddr { 10.89.0.1 } udp dport 53 accept",
            "ip daddr { 10.89.0.1 } tcp dport 53 accept",
            "ip daddr 10.89.0.2 tcp dport 3000 accept",
            "tcp dport { 80, 443, 3306, 5432 } accept",
        ];
        expected.sort_unstable();
        assert_eq!(accepted_lines(&r), expected, "{r}");
    }

    #[test]
    fn inward_addresses_are_rejected_before_the_web_is_accepted() {
        let r = full();
        let web = line(&r, &[WEB]);
        for range in INWARD_RANGES {
            assert!(line(&r, &[range, "reject"]) < web, "{range}:\n{r}");
        }
        assert!(line(&r, &["meta nfproto ipv6", "reject"]) < web, "{r}");
    }

    #[test]
    fn inward_ipv6_and_host_addresses_are_rejected_before_extra_egress_ports() {
        let extra = ports(&[5432, 3306]);
        let r = rules(&[RESOLVER], Some(cache()), &[PUBLIC_HOST], &extra);
        let egress = line(&r, &["tcp dport { 80, 443, 3306, 5432 } accept"]);
        for range in INWARD_RANGES {
            assert!(line(&r, &[range, "reject"]) < egress, "{range}:\n{r}");
        }
        assert!(line(&r, &["meta nfproto ipv6", "reject"]) < egress, "{r}");
        assert!(line(&r, &["203.0.113.7", "reject"]) < egress, "{r}");
    }

    #[test]
    fn the_hosts_own_public_address_is_rejected() {
        let r = full();
        assert!(
            line(&r, &["203.0.113.7", "reject"]) < line(&r, &[WEB]),
            "{r}"
        );
    }

    /// The resolver and the cache are private addresses, so they are let through first.
    #[test]
    fn the_resolver_and_the_cache_are_accepted_before_private_ranges_are_rejected() {
        let r = full();
        let private = line(&r, &["10.0.0.0/8", "reject"]);
        assert!(line(&r, &["dport 53 accept"]) < private, "{r}");
        assert!(line(&r, &["dport 3000 accept"]) < private, "{r}");
    }

    #[test]
    fn without_a_cache_or_a_host_address_nothing_is_left_empty() {
        let r = rules(&[RESOLVER], None, &[], &[]);
        assert!(!r.contains("dport 3000"), "{r}");
        // nft refuses an empty set.
        assert!(!r.replace(' ', "").contains("{}"), "{r}");
        line(&r, &[WEB]);
    }

    #[test]
    fn every_repository_has_a_network_of_its_own() {
        let names = ["a/b", "a/c", "a-b/c", "a/b-c"].map(network_name);
        for (i, n) in names.iter().enumerate() {
            assert!(!names[i + 1..].contains(n), "{names:?}");
            assert_ne!(n, "runpool-cache");
            assert!(
                n.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)),
                "{n}"
            );
        }
        assert_eq!(network_name("a/b"), names[0]);
    }

    /// `nomap` gives a container the ids 0-65535 only; a range past that makes the example
    /// image's nested Podman fail.
    #[test]
    fn the_example_image_asks_for_no_id_that_a_strict_runner_does_not_have() {
        let ranges: Vec<(u32, u32)> = include_str!("../examples/Dockerfile")
            .replace("\\n", " ")
            .split(['\'', ' '])
            .filter_map(|w| w.strip_prefix("runner:"))
            .filter_map(|w| {
                let (start, count) = w.split_once(':')?;
                Some((start.parse().ok()?, count.parse().ok()?))
            })
            .collect();
        assert!(!ranges.is_empty());
        for (start, count) in ranges {
            assert!(start + count <= 65536, "runner:{start}:{count}");
        }
    }
}
