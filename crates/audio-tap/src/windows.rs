//! Windows: captures what one app plays (process loopback), or everything the speakers play.

use crate::{Error, Target};
use std::{sync::mpsc, thread, time::Duration};
use windows::{
    Win32::{
        Foundation::{CloseHandle, HANDLE},
        Media::Audio::{
            AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_LOOPBACK,
            AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, AUDIOCLIENT_ACTIVATION_PARAMS,
            AUDIOCLIENT_ACTIVATION_PARAMS_0, AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
            AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS, ActivateAudioInterfaceAsync,
            IActivateAudioInterfaceAsyncOperation, IActivateAudioInterfaceCompletionHandler,
            IActivateAudioInterfaceCompletionHandler_Impl, IAudioCaptureClient, IAudioClient,
            IMMDeviceEnumerator, MMDeviceEnumerator,
            PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
            VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, WAVEFORMATEX, eConsole, eRender,
        },
        System::{
            Com::{
                BLOB, CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
                IAgileObject,
                StructuredStorage::{
                    PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0,
                },
            },
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
                TH32CS_SNAPPROCESS,
            },
            Variant::VT_BLOB,
        },
    },
    core::{Interface, Ref, implement},
};

const RATE: u32 = 48_000;
const CHANNELS: u16 = 2;
/// The capture buffer, in 100-nanosecond units: 200 ms.
const BUFFER: i64 = 2_000_000;
const WAVE_FORMAT_IEEE_FLOAT: u16 = 3;

impl From<windows::core::Error> for Error {
    fn from(error: windows::core::Error) -> Self {
        Self::Audio(error.message())
    }
}

// Windows calls this from its own thread, so it must say it works on any thread.
#[implement(IActivateAudioInterfaceCompletionHandler, IAgileObject)]
struct Done(mpsc::Sender<()>);

impl windows::Win32::System::Com::IAgileObject_Impl for Done_Impl {}

impl IActivateAudioInterfaceCompletionHandler_Impl for Done_Impl {
    fn ActivateCompleted(
        &self,
        _: Ref<IActivateAudioInterfaceAsyncOperation>,
    ) -> windows::core::Result<()> {
        let _ = self.0.send(());
        Ok(())
    }
}

pub struct Capture {
    client: IAudioClient,
    capture: IAudioCaptureClient,
}

fn format() -> WAVEFORMATEX {
    let block = CHANNELS * 4;
    WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_IEEE_FLOAT,
        nChannels: CHANNELS,
        nSamplesPerSec: RATE,
        nAvgBytesPerSec: RATE * u32::from(block),
        nBlockAlign: block,
        wBitsPerSample: 32,
        cbSize: 0,
    }
}

fn process_client(pid: u32) -> Result<IAudioClient, Error> {
    let mut params = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: pid,
                // Chrome and Spotify play sound from child processes.
                ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
            },
        },
    };
    // Not dropped: dropping a PROPVARIANT frees its blob, and this blob lives on the stack.
    let variant = std::mem::ManuallyDrop::new(PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: VT_BLOB,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: PROPVARIANT_0_0_0 {
                    blob: BLOB {
                        cbSize: size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32,
                        pBlobData: (&raw mut params).cast(),
                    },
                },
            }),
        },
    });
    let (sender, done) = mpsc::channel();
    let handler: IActivateAudioInterfaceCompletionHandler = Done(sender).into();
    // SAFETY: `params` and `variant` live until the wait below ends.
    let operation = unsafe {
        ActivateAudioInterfaceAsync(
            VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
            &IAudioClient::IID,
            Some(&raw const *variant),
            &handler,
        )?
    };
    done.recv_timeout(Duration::from_secs(5))
        .map_err(|_| Error::Audio("Windows did not answer the capture request".into()))?;
    let mut result = windows::core::HRESULT(0);
    let mut client = None;
    // SAFETY: both pointers are valid for the call.
    unsafe { operation.GetActivateResult(&mut result, &mut client)? };
    result.ok()?;
    let client: IAudioClient = client
        .ok_or_else(|| Error::Audio("no audio client".into()))?
        .cast()?;
    Ok(client)
}

fn system_client() -> Result<IAudioClient, Error> {
    // SAFETY: plain COM calls with valid arguments.
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
        Ok(device.Activate(CLSCTX_ALL, None)?)
    }
}

impl Capture {
    pub fn open(target: Target) -> Result<Self, Error> {
        // SAFETY: COM setup for this thread. It is safe to call more than once.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let client = match target {
            Target::Process(pid) => process_client(pid)?,
            Target::System => system_client()?,
        };
        let format = format();
        // SAFETY: the format lives for the call. The client copies it.
        unsafe {
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK
                    | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                    | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                BUFFER,
                0,
                &format,
                None,
            )?;
            let capture: IAudioCaptureClient = client.GetService()?;
            client.Start()?;
            Ok(Self { client, capture })
        }
    }

    pub fn sample_rate(&self) -> u32 {
        RATE
    }

    /// Waits a little, then adds all new sound to `out` as mono samples.
    pub fn read(&mut self, out: &mut Vec<f32>) -> Result<(), Error> {
        // shortcut: polls every 10 ms, switch to an event handle if the wakeups ever show in CPU use.
        thread::sleep(Duration::from_millis(10));
        // SAFETY: the buffer is read only between GetBuffer and ReleaseBuffer.
        unsafe {
            while self.capture.GetNextPacketSize()? > 0 {
                let mut data = std::ptr::null_mut();
                let mut frames = 0;
                let mut flags = 0;
                self.capture
                    .GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                let count = frames as usize * usize::from(CHANNELS);
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() {
                    out.extend(std::iter::repeat_n(0.0, frames as usize));
                } else {
                    let samples = std::slice::from_raw_parts(data.cast::<f32>(), count);
                    out.extend(
                        samples
                            .chunks_exact(usize::from(CHANNELS))
                            .map(|pair| pair.iter().sum::<f32>() / f32::from(CHANNELS)),
                    );
                }
                self.capture.ReleaseBuffer(frames)?;
            }
        }
        Ok(())
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        // SAFETY: stopping a started client is always allowed.
        let _ = unsafe { self.client.Stop() };
    }
}

/// The first process with this file name whose parent has another name.
pub fn find_process(file: &str) -> Option<u32> {
    let mut found = Vec::new();
    // SAFETY: the snapshot handle is closed below, and the entry has its size set.
    unsafe {
        let snapshot: HANDLE = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more {
            let length = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
            let name = String::from_utf16_lossy(&entry.szExeFile[..length]);
            found.push((entry.th32ProcessID, entry.th32ParentProcessID, name));
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    crate::root(&found, file)
}
