p='src/pool.rs'
s=open(p).read()
def rep(a,b,n=1):
    global s
    assert s.count(a)==n,(a,s.count(a))
    s=s.replace(a,b)
a=s.index('        fn runner(&self) -> Option<&String> {'); b=s.index('        fn helper_name(&self) -> String {')
s=s[:a]+'''        /// The call that makes the runner's container: `create` when a hook is copied into it
        /// before it starts, `run` otherwise.
        fn runner(&self) -> Option<&String> {
            self.calls.iter().find(|c| is_runner(c))
        }

        fn runner_at(&self) -> usize {
            self.at("runner", is_runner)
        }

'''+s[b:]
rep('''    /// The word following `flag`''','''    #[cfg(unix)]
    fn is_runner(call: &str) -> bool {
        call.starts_with("run --rm --name ") || call.starts_with("create --rm --name ")
    }

    /// The word following `flag`''')
import re
s,n=re.subn(r'job\.at\("runner", \|c\| c\.starts_with\("run --rm --name "\)\)','job.runner_at()',s)
assert n==2,n
rep('''        assert!(job.helper() < load && load < confirm && confirm < runner);''','''        assert!(job.helper() < load && load < confirm && confirm < runner);
        let hook = job.at("hook copy", |c| c.starts_with("cp "));
        let start = job.at("start", |c| c.starts_with("start --attach "));
        assert!(runner < hook && hook < start, "{:#?}", job.calls);''')
rep('''        let runner = job.runner_at();
        assert!(job.helper_is_removed_after(runner), "{:#?}", job.calls);''','''        let start = job.at("start", |c| c.starts_with("start --attach "));
        assert!(job.helper_is_removed_after(start), "{:#?}", job.calls);''')
open(p,'w').write(s)

p='src/runtime.rs'
s=open(p).read()
rep('''pub struct InstanceLock {
    _file: File,
}
''','''pub struct InstanceLock {
    file: File,
}

impl Drop for InstanceLock {
    fn drop(&mut self) {
        // Closing alone is not enough: a child forked by another thread holds a copy of the
        // descriptor until it execs, and the lock stays with it.
        let _ = FileExt::unlock(&self.file);
    }
}
''')
rep('Some(InstanceLock { _file: file })','Some(InstanceLock { file })')
open(p,'w').write(s)
