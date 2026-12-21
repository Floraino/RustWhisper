use win_audio::{
    Win32::{
        Media::Audio::{
            AudioSessionStateActive, DEVICE_STATE_ACTIVE, IAudioSessionControl2,
            IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eCapture,
        },
        System::Com::{
            CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
        },
    },
    core::Interface,
};

struct Apartment;

impl Drop for Apartment {
    fn drop(&mut self) {
        // Every successful initialization, including S_FALSE, needs a matching release.
        unsafe { CoUninitialize() };
    }
}

/// Poll capture-session metadata on a worker thread. No audio client is opened.
pub fn external_mic() -> Option<bool> {
    // SAFETY: COM interfaces remain on this thread and drop before the apartment.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().ok()?;
        let _apartment = Apartment;
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let devices = enumerator
            .EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)
            .ok()?;
        let count = devices.GetCount().ok()?;
        if count == 0 {
            return None;
        }
        let own = std::process::id();
        any_active((0..count).map(|index| device_active(devices.Item(index).ok()?, own)))
    }
}

fn device_active(device: IMMDevice, own: u32) -> Option<bool> {
    // SAFETY: all controls belong to this poll and are queried on the same COM thread.
    unsafe {
        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None).ok()?;
        let sessions = manager.GetSessionEnumerator().ok()?;
        let count = sessions.GetCount().ok()?;
        any_active((0..count).map(|index| {
            let session = sessions.GetSession(index).ok()?;
            if session.GetState().ok()? != AudioSessionStateActive {
                return Some(false);
            }
            let control: IAudioSessionControl2 = session.cast().ok()?;
            // GetProcessId's safe result mapping loses AUDCLNT_S_NO_SINGLE_PROCESS.
            // A shared session may contain our PID without belonging to us alone.
            let mut pid = 0;
            let status = (control.vtable().GetProcessId)(control.as_raw(), &mut pid);
            owner(status.0, pid, own)
        }))
    }
}

fn owner(status: i32, pid: u32, own: u32) -> Option<bool> {
    (status == 0 && pid != 0).then_some(pid != own)
}

fn any_active(samples: impl IntoIterator<Item = Option<bool>>) -> Option<bool> {
    let mut result = Some(false);
    for sample in samples {
        match sample {
            Some(true) => return Some(true),
            None => result = None,
            Some(false) => {}
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_session_wins_over_own_or_failed_session() {
        let own = owner(0, 11, 11);
        let other = owner(0, 22, 11);
        assert_eq!(any_active([own]), Some(false));
        assert_eq!(any_active([own, None, other]), Some(true));
        assert_eq!(any_active([own, None]), None);
        assert_eq!(any_active([]), Some(false));
    }

    #[test]
    fn ambiguous_identity_never_confirms_release() {
        assert_eq!(owner(1, 11, 11), None);
        assert_eq!(owner(-1, 22, 11), None);
        assert_eq!(owner(0, 0, 11), None);
    }
}
