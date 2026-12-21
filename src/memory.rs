#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Memory {
    pub app: u64,
    pub speech: u64,
    pub text: u64,
}

fn measure(
    root: u32,
    children: impl Fn(u32) -> Option<Vec<(u32, String)>>,
    resident: impl Fn(u32) -> Option<u64>,
) -> Option<Memory> {
    let mut memory = Memory {
        app: resident(root)?,
        speech: 0,
        text: 0,
    };
    let mut parents = vec![root];
    while let Some(parent) = parents.pop() {
        for (pid, name) in children(parent)? {
            match name.as_str() {
                "rw-engine-v4" | "rw-nemotron-v1" if parent == root => {
                    memory.speech += resident(pid)?
                }
                "ollama" => {
                    memory.text += resident(pid)?;
                    parents.push(pid);
                }
                "llama-server" => memory.text += resident(pid)?,
                _ => {}
            }
        }
    }
    Some(memory)
}

#[cfg(windows)]
pub fn sample() -> Option<Memory> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::{
        Foundation::{ERROR_NO_MORE_FILES, GetLastError, INVALID_HANDLE_VALUE},
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
                TH32CS_SNAPPROCESS,
            },
            ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX2},
            Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
        },
    };

    fn resident(pid: u32) -> Option<u64> {
        let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if raw.is_null() {
            return None;
        }
        let process = unsafe { OwnedHandle::from_raw_handle(raw) };
        let mut info = PROCESS_MEMORY_COUNTERS_EX2::default();
        let size = size_of_val(&info) as u32;
        let ok = unsafe {
            K32GetProcessMemoryInfo(
                process.as_raw_handle(),
                std::ptr::from_mut(&mut info).cast(),
                size,
            )
        };
        // Versões antigas do Windows podem preencher apenas os contadores básicos.
        (ok != 0 && info.cb == size).then_some(info.PrivateWorkingSetSize as u64)
    }

    let raw = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if raw == INVALID_HANDLE_VALUE {
        return None;
    }
    let snapshot = unsafe { OwnedHandle::from_raw_handle(raw) };
    let children = |parent| {
        let mut list = Vec::new();
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut ok = unsafe { Process32FirstW(snapshot.as_raw_handle(), &mut entry) };
        while ok != 0 {
            if entry.th32ParentProcessID == parent {
                let end = entry.szExeFile.iter().position(|&c| c == 0)?;
                let name = String::from_utf16_lossy(&entry.szExeFile[..end]).to_ascii_lowercase();
                if let Some(stem) = name.strip_suffix(".exe") {
                    list.push((entry.th32ProcessID, stem.to_owned()));
                }
            }
            ok = unsafe { Process32NextW(snapshot.as_raw_handle(), &mut entry) };
        }
        (unsafe { GetLastError() } == ERROR_NO_MORE_FILES).then_some(list)
    };
    measure(std::process::id(), children, resident)
}

#[cfg(target_os = "macos")]
pub fn sample() -> Option<Memory> {
    fn resident(pid: u32) -> Option<u64> {
        let mut info: libc::proc_taskinfo = unsafe { std::mem::zeroed() };
        let size = size_of_val(&info) as i32;
        let bytes = unsafe {
            libc::proc_pidinfo(
                pid as i32,
                libc::PROC_PIDTASKINFO,
                0,
                std::ptr::from_mut(&mut info).cast(),
                size,
            )
        };
        (bytes == size).then_some(info.pti_resident_size)
    }

    fn children(parent: u32) -> Option<Vec<(u32, String)>> {
        let mut pids = [0i32; 64];
        let count = unsafe {
            libc::proc_listchildpids(
                parent as i32,
                pids.as_mut_ptr().cast(),
                size_of_val(&pids) as i32,
            )
        } as usize;
        if count >= pids.len() {
            return None;
        }
        let mut list = Vec::new();
        for &pid in &pids[..count] {
            let mut name = [0u8; 64];
            let n = unsafe { libc::proc_name(pid, name.as_mut_ptr().cast(), name.len() as u32) };
            if n <= 0 {
                return None;
            }
            list.push((
                pid as u32,
                String::from_utf8_lossy(&name[..n as usize]).into_owned(),
            ));
        }
        Some(list)
    }
    measure(std::process::id(), children, resident)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_our_engines_and_their_text_workers() {
        let children = |parent| {
            Some(match parent {
                1 => vec![
                    (2, "rw-engine-v4".into()),
                    (3, "ollama".into()),
                    (4, "other".into()),
                    (5, "ollama".into()),
                    (10, "rw-nemotron-v1".into()),
                ],
                3 => vec![(6, "llama-server".into()), (7, "ollama-helper".into())],
                5 => vec![(8, "ollama".into())],
                8 => vec![(9, "llama-server".into())],
                _ => panic!("processo fora da árvore do Ollama"),
            })
        };
        let resident = |pid| match pid {
            4 | 7 => panic!("não deve medir um processo alheio"),
            _ => Some(u64::from(pid) * 1024),
        };
        assert_eq!(
            measure(1, children, resident),
            Some(Memory {
                app: 1024,
                speech: 12 * 1024,
                text: (3 + 5 + 6 + 8 + 9) * 1024
            })
        );
        assert_eq!(measure(1, children, |pid| (pid != 6).then_some(1)), None);
    }

    #[test]
    fn measures_live_test_process() {
        assert!(sample().is_some_and(|m| m.app > 0));
    }
}
