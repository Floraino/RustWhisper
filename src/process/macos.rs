#[cfg(target_os = "macos")]
pub(crate) use native::{running, spawn, terminate};

// None como destino encerra o registro inteiro, inclusive para workers que ainda vão iniciar.
pub(super) fn stop(groups: &mut Option<Vec<u32>>, target: Option<u32>, mut kill: impl FnMut(i32)) {
    let Some(active) = groups else { return };
    active.retain(|&pid| {
        if target.is_some_and(|other| pid != other) {
            return true;
        }
        if let Ok(group @ 2..) = i32::try_from(pid) {
            kill(group);
        }
        false
    });
    if target.is_none() {
        *groups = None;
    }
}

#[cfg(target_os = "macos")]
mod native {
    use super::super::OFFLINE;
    use anyhow::{Context, Result, ensure};
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Command};
    use std::sync::{LazyLock, Mutex};

    static GROUPS: Mutex<Option<Vec<u32>>> = Mutex::new(Some(Vec::new()));
    static REGISTERED: LazyLock<bool> = LazyLock::new(|| unsafe { libc::atexit(shutdown) == 0 });

    pub(crate) fn spawn(command: &mut Command) -> Result<Child> {
        ensure!(*REGISTERED, OFFLINE);
        let mut groups = GROUPS.lock().unwrap_or_else(|e| e.into_inner());
        let active = groups.as_mut().context(OFFLINE)?;
        let child = command.process_group(0).spawn().context(OFFLINE)?;
        active.push(child.id());
        Ok(child)
    }

    // Não colher o filho aqui. O PID continua reservado até retirarmos o grupo do registro.
    pub(crate) fn running(pid: u32) -> Result<bool> {
        let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
        let flags = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
        ensure!(
            unsafe { libc::waitid(libc::P_PID, pid, &mut info, flags) } == 0,
            OFFLINE
        );
        Ok(unsafe { info.si_pid() } == 0)
    }

    fn cleanup(pid: Option<u32>) {
        let mut groups = GROUPS.lock().unwrap_or_else(|e| e.into_inner());
        super::stop(&mut groups, pid, |group| unsafe {
            libc::killpg(group, libc::SIGKILL);
        });
    }

    pub(crate) fn terminate(pid: u32) {
        cleanup(Some(pid));
    }

    extern "C" fn shutdown() {
        cleanup(None);
    }
}
