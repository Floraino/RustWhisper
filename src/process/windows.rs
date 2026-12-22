use anyhow::{Context, Result, ensure};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::process::Child;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};

pub(crate) fn attach(mut child: Child) -> Result<(Child, OwnedHandle)> {
    // O Windows fecha o último handle mesmo se o app sair com o auxiliar ainda iniciando.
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
