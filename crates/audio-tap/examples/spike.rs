//! Captures 4 seconds from one app or the speakers and prints how loud it was.
//! Usage: cargo run -p audio-tap --example spike -- Spotify.exe

fn main() {
    let target = match std::env::args().nth(1) {
        Some(file) => {
            audio_tap::Target::Process(audio_tap::find_process(&file).expect("process not found"))
        }
        None => audio_tap::Target::System,
    };
    let mut capture = audio_tap::Capture::open(target).expect("capture failed");
    let mut samples = Vec::new();
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < 4 {
        capture.read(&mut samples).expect("read failed");
    }
    let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt();
    let seconds = samples.len() as f32 / capture.sample_rate() as f32;
    println!("{target:?}: {seconds:.2} s of sound, loudness {rms:.4}");
}
