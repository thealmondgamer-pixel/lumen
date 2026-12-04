//! Plays a very quiet 120 BPM kick to a virtual cable (not the speakers), captures this
//! process with process loopback and counts beats. Usage: cargo run --example selftest -- CABLE

#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    use std::time::{Duration, Instant};
    use windows::Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Media::Audio::*,
        System::Com::{
            CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, STGM_READ,
        },
    };
    let wanted = std::env::args().nth(1).expect("give part of a device name");
    let render = std::thread::spawn(move || -> windows::core::Result<()> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let list = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            let mut device = None;
            for i in 0..list.GetCount()? {
                let item = list.Item(i)?;
                let name = item
                    .OpenPropertyStore(STGM_READ)?
                    .GetValue(&PKEY_Device_FriendlyName)?
                    .to_string();
                println!("  speaker: {name}");
                if name.contains(&wanted) && device.is_none() {
                    println!("playing to: {name}");
                    device = Some(item);
                }
            }
            let device = device.expect("no device with that name");
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
            let format = WAVEFORMATEX {
                wFormatTag: 3,
                nChannels: 2,
                nSamplesPerSec: 48_000,
                nAvgBytesPerSec: 384_000,
                nBlockAlign: 8,
                wBitsPerSample: 32,
                cbSize: 0,
            };
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                2_000_000,
                0,
                &format,
                None,
            )?;
            let size = client.GetBufferSize()?;
            let out: IAudioRenderClient = client.GetService()?;
            client.Start()?;
            let mut n = 0_u64;
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(8) {
                let free = size - client.GetCurrentPadding()?;
                let data = out.GetBuffer(free)?.cast::<f32>();
                for i in 0..free as usize {
                    let t = n as f32 / 48_000.0;
                    let since = t % 0.5;
                    let kick =
                        (std::f32::consts::TAU * (50.0 + 80.0 * (-since * 30.0).exp()) * since)
                            .sin()
                            * (-since * 18.0).exp();
                    let value = kick * 0.002;
                    *data.add(i * 2) = value;
                    *data.add(i * 2 + 1) = value;
                    n += 1;
                }
                out.ReleaseBuffer(free, 0)?;
                std::thread::sleep(Duration::from_millis(20));
            }
            client.Stop()?;
        }
        Ok(())
    });
    std::thread::sleep(Duration::from_millis(300));
    let mut capture = audio_tap::Capture::open(audio_tap::Target::Process(std::process::id()))
        .expect("capture failed");
    let mut analyzer = dsp::Analyzer::new(capture.sample_rate());
    let (mut samples, mut beats, mut frame) = (Vec::new(), Vec::new(), dsp::Frame::default());
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(7) {
        samples.clear();
        capture.read(&mut samples).expect("read failed");
        for chunk in samples.chunks(256) {
            let before = frame.beat;
            frame = analyzer.push(chunk);
            // The same frame comes back until the next step, so count only new beats.
            if frame.beat == 1.0 && before < 1.0 {
                beats.push(start.elapsed().as_secs_f32());
            }
        }
    }
    render.join().expect("render thread").ok();
    println!(
        "{} beats, bpm {}, energy {:.2}",
        beats.len(),
        frame.bpm,
        frame.energy
    );
    println!(
        "gaps: {:?}",
        beats
            .windows(2)
            .map(|w| (w[1] - w[0]) * 100.0)
            .map(|g| g.round() / 100.0)
            .collect::<Vec<_>>()
    );
    Ok(())
}

#[cfg(not(windows))]
fn main() {}
