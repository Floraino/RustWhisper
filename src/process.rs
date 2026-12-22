//! Encerramento garantido dos executáveis auxiliares junto com o aplicativo.
#[cfg(any(test, target_os = "macos"))]
pub(crate) mod macos;
#[cfg(windows)]
pub(crate) mod windows;

const OFFLINE: &str = "Processo auxiliar indisponível.";

#[cfg(test)]
mod tests {
    use super::macos;
    #[cfg(target_os = "macos")]
    use anyhow::Result;
    #[cfg(target_os = "macos")]
    use std::process::Command;

    #[test]
    fn mac_shutdown_stops_only_live_private_groups_and_rejects_late_starts() {
        let mut groups = Some(vec![12, 42, 0, 1, u32::MAX]);
        let mut killed = Vec::new();
        let mut stop = |pid| killed.push(pid);
        macos::stop(&mut groups, Some(999), &mut stop);
        macos::stop(&mut groups, Some(42), &mut stop);
        macos::stop(&mut groups, Some(42), &mut stop);
        macos::stop(&mut groups, None, &mut stop);
        macos::stop(&mut groups, Some(12), &mut stop);
        assert_eq!(killed, [42, 12]);
        assert!(groups.is_none());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn mac_interrupted_request_releases_its_private_process() -> Result<()> {
        use std::os::unix::process::ExitStatusExt;
        let mut child = macos::spawn(Command::new("/bin/sleep").arg("30"))?;
        let pid = child.id();
        assert!(macos::running(pid)?);
        assert_eq!(unsafe { libc::getpgid(pid as i32) }, pid as i32);
        macos::terminate(pid);
        let status = child.wait()?;
        assert_eq!(status.signal(), Some(libc::SIGKILL));
        Ok(())
    }
}
