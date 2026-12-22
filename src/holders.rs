//! Who is running a given executable: on Windows such a process keeps the file from being
//! replaced. Elsewhere a running executable can be renamed over, so there is never anyone.

use std::path::Path;

#[cfg(not(windows))]
mod os {
    pub fn running(_exe: &std::path::Path) -> std::io::Result<Vec<u32>> {
        Ok(Vec::new())
    }
    pub fn terminate(_pid: u32) {}
}

#[cfg(windows)]
mod os {
    use std::os::windows::ffi::OsStringExt;
    use std::path::{Path, PathBuf};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::ProcessStatus::K32EnumProcesses;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
        PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    };

    struct Process(HANDLE);

    impl Process {
        fn open(access: u32, pid: u32) -> Option<Self> {
            // SAFETY: no pointers are passed; a null handle means it could not be opened.
            let h = unsafe { OpenProcess(access, 0, pid) };
            (!h.is_null()).then_some(Self(h))
        }

        fn image(&self) -> Option<PathBuf> {
            let mut buf = vec![0u16; 32_768];
            let mut len = buf.len() as u32;
            // SAFETY: `len` is the capacity of `buf` going in and the length written coming out.
            let ok = unsafe { QueryFullProcessImageNameW(self.0, 0, buf.as_mut_ptr(), &mut len) };
            (ok != 0).then(|| std::ffi::OsString::from_wide(&buf[..len as usize]).into())
        }
    }

    impl Drop for Process {
        fn drop(&mut self) {
            // SAFETY: the handle came from `OpenProcess` and is closed once.
            unsafe { CloseHandle(self.0) };
        }
    }

    fn pids() -> std::io::Result<Vec<u32>> {
        let mut pids = vec![0u32; 1024];
        loop {
            let size = std::mem::size_of_val(&pids[..]) as u32;
            let mut used = 0;
            // SAFETY: `size` is the size of `pids` in bytes.
            if unsafe { K32EnumProcesses(pids.as_mut_ptr(), size, &mut used) } == 0 {
                return Err(std::io::Error::last_os_error());
            }
            // A full buffer may have been cut short.
            if used < size {
                pids.truncate(used as usize / std::mem::size_of::<u32>());
                return Ok(pids);
            }
            pids.resize(pids.len() * 2, 0);
        }
    }

    /// Other processes whose image is the file `exe`. Compared as files, never by name: the
    /// installer is a `runpool.exe` too.
    pub fn running(exe: &Path) -> std::io::Result<Vec<u32>> {
        let Ok(exe) = exe.canonicalize() else {
            return Ok(Vec::new()); // no file, so nobody runs it
        };
        let me = std::process::id();
        Ok(pids()?
            .into_iter()
            .filter(|&pid| pid != me)
            .filter(|&pid| {
                Process::open(PROCESS_QUERY_LIMITED_INFORMATION, pid)
                    .and_then(|p| p.image())
                    .and_then(|image| image.canonicalize().ok())
                    .is_some_and(|image| image == exe)
            })
            .collect())
    }

    /// End `pid` and wait for it to be gone. A failure shows up in the next [`running`].
    pub fn terminate(pid: u32) {
        if let Some(p) = Process::open(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, pid) {
            // SAFETY: the handle is open with the two rights these calls need.
            unsafe {
                TerminateProcess(p.0, 1);
                WaitForSingleObject(p.0, 10_000);
            }
        }
    }
}

/// PIDs of the other processes running `exe`.
pub fn running(exe: &Path) -> std::io::Result<Vec<u32>> {
    os::running(exe)
}

pub fn terminate(pid: u32) {
    os::terminate(pid)
}
