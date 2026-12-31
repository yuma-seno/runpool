def sub(f,a,b):
    s=open(f).read(); assert s.count(a)==1,(f,a,s.count(a)); open(f,'w').write(s.replace(a,b))
A='#[allow(dead_code)] // Until the implementation reads it.\n'
sub('src/limits.rs','use crate::config::RepoConfig;\n','// Until the implementation calls these.\n#![allow(dead_code)]\n\nuse crate::config::RepoConfig;\n')
sub('src/config.rs','    pub fn runner_count(&self) -> usize {','    #[allow(dead_code)] // Until the implementation calls it.\n    pub fn runner_count(&self) -> usize {')
sub('src/pool.rs','    pub runners: Arc<AtomicUsize>,\n    pub watch: Watch,','    '+A+'    pub runners: Arc<AtomicUsize>,\n    '+A+'    pub watch: Watch,')
sub('src/pool.rs','pub struct Watch {\n',A+'pub struct Watch {\n')
sub('src/pool.rs','    const MEMORY: u64','    #[cfg(unix)]\n    const MEMORY: u64')
sub('src/pool.rs','''            assert!(job.helper_is_removed_after(probe), "{:#?}", job.calls);
''','''            // Refusing before the helper is started leaves nothing to remove.
            if job.calls.iter().any(|c| c.starts_with("run -d ")) {
                assert!(
                    job.helper_is_removed_after(job.helper()),
                    "{:#?}",
                    job.calls
                );
            }
''')
sub('src/pool.rs','''            let probe = job.at("probe", |c| c.contains("memory.max"));
            // Refusing''','''            job.at("probe", |c| c.contains("memory.max"));
            // Refusing''')
