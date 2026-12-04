//! Prints the peak meter of every app on every speaker, to see where sound goes.

#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    use windows::{
        Win32::{
            Media::Audio::{
                DEVICE_STATE_ACTIVE, Endpoints::IAudioMeterInformation, IAudioSessionControl2,
                IAudioSessionManager2, IMMDeviceEnumerator, MMDeviceEnumerator, eRender,
            },
            System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx},
        },
        core::Interface,
    };
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let default = devices
            .GetDefaultAudioEndpoint(eRender, windows::Win32::Media::Audio::eConsole)?
            .GetId()?
            .to_string()?;
        let list = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for i in 0..list.GetCount()? {
            let device = list.Item(i)?;
            let id = device.GetId()?.to_string()?;
            let meter: IAudioMeterInformation = device.Activate(CLSCTX_ALL, None)?;
            println!(
                "speaker {i}{} peak {:.3}",
                if id == default { " (default)" } else { "" },
                meter.GetPeakValue()?
            );
            let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
            let sessions = manager.GetSessionEnumerator()?;
            for j in 0..sessions.GetCount()? {
                let session = sessions.GetSession(j)?;
                let pid = session
                    .cast::<IAudioSessionControl2>()?
                    .GetProcessId()
                    .unwrap_or(0);
                let peak = session.cast::<IAudioMeterInformation>()?.GetPeakValue()?;
                if pid != 0 {
                    println!("    pid {pid} peak {peak:.3}");
                }
            }
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn main() {}
