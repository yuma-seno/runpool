//! The network wall around a `strict` runner: a helper container owns the network namespace,
//! loads nft rules into it, and the runner joins it without the capability to change them.

use std::net::{Ipv4Addr, SocketAddrV4};

/// The network of one repository's runners and cache server.
#[cfg_attr(not(test), allow(dead_code))]
pub fn network_name(_pool: &str) -> String {
    String::new()
}

/// The nft ruleset of a runner's namespace: what it may send, and nothing else.
#[cfg_attr(not(test), allow(dead_code))]
pub fn rules(_resolvers: &[Ipv4Addr], _cache: Option<SocketAddrV4>, _host: &[Ipv4Addr]) -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RESOLVER: Ipv4Addr = Ipv4Addr::new(10, 89, 0, 1);
    const PUBLIC_HOST: Ipv4Addr = Ipv4Addr::new(203, 0, 113, 7);
    const WEB: &str = "tcp dport { 80, 443 } accept";

    fn cache() -> SocketAddrV4 {
        "10.89.0.2:3000".parse().unwrap()
    }

    fn full() -> String {
        rules(&[RESOLVER], Some(cache()), &[PUBLIC_HOST])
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
        let accepted: Vec<&str> = r
            .lines()
            .map(str::trim)
            .filter(|l| l.ends_with("accept") && !l.contains("policy"))
            .collect();
        let mut expected = vec![
            "oif lo accept",
            "ct state established,related accept",
            "ip daddr { 10.89.0.1 } udp dport 53 accept",
            "ip daddr { 10.89.0.1 } tcp dport 53 accept",
            "ip daddr 10.89.0.2 tcp dport 3000 accept",
            WEB,
        ];
        let mut got = accepted.clone();
        got.sort_unstable();
        expected.sort_unstable();
        assert_eq!(got, expected, "{r}");
    }

    #[test]
    fn inward_addresses_are_rejected_before_the_web_is_accepted() {
        let r = full();
        let web = line(&r, &[WEB]);
        for range in [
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
        ] {
            assert!(line(&r, &[range, "reject"]) < web, "{range}:\n{r}");
        }
        assert!(line(&r, &["meta nfproto ipv6", "reject"]) < web, "{r}");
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
        let r = rules(&[RESOLVER], None, &[]);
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
