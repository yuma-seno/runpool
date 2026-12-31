def sub(p, old, new, count=1):
    s = open(p).read()
    assert s.count(old) == count, (p, old, s.count(old))
    open(p, 'w').write(s.replace(old, new))

# Stubs that fail on the assertions, unused outside tests until #193 is implemented.
p = 'src/wall.rs'
sub(p, "pub fn network_name(_pool: &str) -> String {\n    todo!(\"#193\")\n}",
    "#[cfg_attr(not(test), allow(dead_code))]\npub fn network_name(_pool: &str) -> String {\n    String::new()\n}")
s = open(p).read()
a = s.index("/// The nft ruleset"); b = s.index("#[cfg(test)]\nmod tests")
open(p, 'w').write(s[:a] + '''/// The nft ruleset of a runner's namespace: what it may send, and nothing else.
#[cfg_attr(not(test), allow(dead_code))]
pub fn rules(_resolvers: &[Ipv4Addr], _cache: Option<SocketAddrV4>, _host: &[Ipv4Addr]) -> String {
    String::new()
}

''' + s[b:])

sub('src/github.rs', "        pub async fn registering()", "        #[cfg(unix)]\n        pub async fn registering()")

# These two are about the visibility lookup, so they must not depend on a helper starting.
p = 'src/pool.rs'
sub(p, 'register("nested_containers = true\\n", Visibility::Public)', 'register(VISIBILITY_CHECKED, Visibility::Public)')
sub(p, 'register("nested_containers = true\\n", Visibility::Private)', 'register(VISIBILITY_CHECKED, Visibility::Private)')
sub(p, '    const JIT: &str = "POST /repos/a/b/actions/runners/generate-jitconfig";\n',
    '''    const JIT: &str = "POST /repos/a/b/actions/runners/generate-jitconfig";

    /// `custom`, so that no engine is needed on the way to the registration.
    const VISIBILITY_CHECKED: &str = "isolation = \\"custom\\"\\nnested_containers = true\\n";
''')

p = 'src/cache.rs'
sub(p, 'assert!(has("API_BASE_URL=http://runpool-cache-a-b:3000"));',
    'assert!(has(&format!(\n            "API_BASE_URL=http://{}:3000",\n            container_name("a/b")\n        )));')
sub(p, '.any(|w| w == ["-e", "ACTIONS_RESULTS_URL=http://runpool-cache-a-b:3000/"]));',
    '.any(|w| w\n                == [\n                    "-e".to_string(),\n                    format!("ACTIONS_RESULTS_URL=http://{}:3000/", container_name("a/b")),\n                ]));')
sub(p, '    #[test]\n    fn each_repo_gets_its_own_folder_unless_one_is_configured() {',
    '''    #[test]
    fn the_server_joins_its_own_repositorys_network() {
        let a = run_args(&cfg(), "srv", "a/b", Path::new("/d"));
        let network = crate::wall::network_name("a/b");
        assert!(
            a.windows(2)
                .any(|w| w == ["--network".to_string(), network.clone()]),
            "{a:?}"
        );
    }

    /// `a-b/c` and `a/b-c` read the same once the slash is gone; sharing a name would let one
    /// repository's jobs read the other's cache, and starting one server would remove the other.
    #[test]
    fn repositories_that_differ_only_in_where_the_slash_is_share_nothing() {
        let (c, s) = (cfg(), Path::new("/state"));
        assert_ne!(container_name("a-b/c"), container_name("a/b-c"));
        assert_ne!(data_dir(&c, s, "a-b/c"), data_dir(&c, s, "a/b-c"));
    }

    #[test]
    fn each_repo_gets_its_own_folder_unless_one_is_configured() {''')
