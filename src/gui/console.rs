//! Windows: runpool is a console-subsystem program so the CLI, pipes and exit codes work. A
//! resident process that Explorer or the logon task started would show an empty console
//! window for as long as it runs; it detaches from that console. One started from a shell
//! shares the console with the shell and keeps it (and runs in the foreground).

/// Free the console when this process is its only user. Returns whether it did.
#[cfg(windows)]
pub fn detach_if_alone() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetConsoleProcessList(process_list: *mut u32, process_count: u32) -> u32;
        fn FreeConsole() -> i32;
    }
    let mut list = [0u32; 2];
    // Returns how many processes are attached (more than the buffer holds is fine: we only
    // care whether it is exactly one), or 0 when there is no console at all.
    let attached = unsafe { GetConsoleProcessList(list.as_mut_ptr(), list.len() as u32) };
    attached == 1 && unsafe { FreeConsole() } != 0
}

#[cfg(not(windows))]
pub fn detach_if_alone() -> bool {
    false
}
