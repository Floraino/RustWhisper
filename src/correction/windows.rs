use anyhow::{Context, Result, ensure};
use std::net::Ipv4Addr;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::process::Child;
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, TCP_TABLE_OWNER_PID_LISTENER,
};
use windows_sys::Win32::Networking::WinSock::AF_INET;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};

pub(crate) fn attach(mut child: Child) -> Result<(Child, OwnedHandle)> {
    // O Windows fecha o último handle mesmo se o app sair com o modelo ainda carregando.
    let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    let attached = !raw.is_null()
        && unsafe {
            SetInformationJobObject(
                raw,
                JobObjectExtendedLimitInformation,
                std::ptr::from_ref(&limits).cast(),
                size_of_val(&limits) as u32,
            ) != 0
                && AssignProcessToJobObject(raw, child.as_raw_handle()) != 0
        };
    let job = (!raw.is_null()).then(|| unsafe { OwnedHandle::from_raw_handle(raw) });
    if !attached {
        let _ = child.kill();
        let _ = child.wait();
    }
    ensure!(attached, super::OFFLINE);
    Ok((child, job.context(super::OFFLINE)?))
}

pub(super) fn owns_port(port: u16, pid: u32) -> bool {
    let mut bytes = 0;
    let table = |ptr, size| unsafe {
        GetExtendedTcpTable(
            ptr,
            size,
            0,
            AF_INET as u32,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        )
    };
    table(std::ptr::null_mut(), &mut bytes);
    if bytes < 4 {
        return false;
    }
    // A tabela nativa contém uma contagem u32 seguida por linhas alinhadas a u32.
    let mut data = vec![0u32; (bytes as usize).div_ceil(4)];
    if table(data.as_mut_ptr().cast(), &mut bytes) != 0 {
        return false;
    }
    if data[0] as usize > size_of_val(&data[1..]) / size_of::<MIB_TCPROW_OWNER_PID>() {
        return false;
    }
    let rows = unsafe {
        std::slice::from_raw_parts(
            data[1..].as_ptr().cast::<MIB_TCPROW_OWNER_PID>(),
            data[0] as usize,
        )
    };
    rows.iter().any(|row| {
        row.dwOwningPid == pid
            && row.dwLocalAddr.to_ne_bytes() == Ipv4Addr::LOCALHOST.octets()
            && u16::from_be(row.dwLocalPort as u16) == port
    })
}
