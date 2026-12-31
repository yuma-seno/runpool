import re
p='src/pool.rs'
s=open(p).read()
def rep(a,b,n=1):
    global s
    assert s.count(a)==n,(a,s.count(a))
    s=s.replace(a,b)
a=s.index('<<<<<<< HEAD\n    /// `run` arguments'); m=s.index('>>>>>>> refs/remotes/origin/atomaton/issue-186\n',a)+len('>>>>>>> refs/remotes/origin/atomaton/issue-186\n')
s=s[:a]+'''    /// `run` arguments, command and job-started hook of a runner: with a running cache server it
    /// starts through the script that points it at the server, and a `custom` one joins the
    /// server's network (a `strict` one gets its network from its [`Wall`]).
    fn runner_args(&self) -> (Vec<String>, Option<Vec<String>>, Option<String>) {
'''+s[m:]
a=s.index('<<<<<<< HEAD\n        let c = &self.cfg;'); m=s.index('>>>>>>> refs/remotes/origin/atomaton/issue-186\n',a)+len('>>>>>>> refs/remotes/origin/atomaton/issue-186\n')
s=s[:a]+'''        let cached = self.cache_up.load(Ordering::Relaxed);
        let mut child = match self.spawn(name, &jit.encoded_jit_config, wall).await {
'''+s[m:]
rep('''    async fn spawn(&self, name: &str, jit: &str) -> Result<tokio::process::Child> {
        let (run_args, command, hook) = self.runner_args();''','''    async fn spawn(
        &self,
        name: &str,
        jit: &str,
        wall: Option<&Wall>,
    ) -> Result<tokio::process::Child> {
        let (mut run_args, command, hook) = self.runner_args();
        if let Some(wall) = wall {
            run_args.extend(wall.runner_args());
        }''')
rep('pool.spawn("r1", "secret-jit").await','pool.spawn("r1", "secret-jit", None).await')
open(p,'w').write(s)
