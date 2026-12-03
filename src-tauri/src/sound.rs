// Subtle audio cues for dictation start/stop on Linux (Ubuntu).
// Synthesizes pleasant, non-intrusive audio chimes played via cpal.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

#[derive(Default)]
pub struct Cues;

impl Cues {
    pub fn load() -> Self {
        Cues
    }

    pub fn play_start(&self) {
        std::thread::spawn(|| {
            play_chirp(480.0, 720.0, 70);
        });
    }

    pub fn play_stop(&self) {
        std::thread::spawn(|| {
            play_chirp(720.0, 480.0, 70);
        });
    }
}

fn play_chirp(start_freq: f32, end_freq: f32, duration_ms: u32) {
    let host = cpal::default_host();
    let Some(device) = host.default_output_device() else {
        return;
    };
    let Ok(config) = device.default_output_config() else {
        return;
    };

    let sample_rate = config.sample_rate().0;
    let channels = config.channels() as usize;
    if channels == 0 || sample_rate == 0 {
        return;
    }

    let num_frames = (sample_rate as f32 * (duration_ms as f32 / 1000.0)) as usize;
    let mut mono_samples = Vec::with_capacity(num_frames);
    let mut phase = 0.0f32;

    for i in 0..num_frames {
        let t = i as f32 / num_frames as f32;
        let envelope = (t * std::f32::consts::PI).sin().powi(2);
        let freq = start_freq + (end_freq - start_freq) * t;
        phase += 2.0 * std::f32::consts::PI * freq / sample_rate as f32;
        mono_samples.push(phase.sin() * envelope * 0.20);
    }

    let position = Arc::new(Mutex::new(0usize));
    let done = Arc::new(AtomicBool::new(false));

    let pos_clone = Arc::clone(&position);
    let done_clone = Arc::clone(&done);
    let samples_arc = Arc::new(mono_samples);
    let samples_cb = Arc::clone(&samples_arc);

    let err_fn = |err| log::debug!("sound: cpal stream error: {err}");

    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_output_stream(
            &config.into(),
            move |data: &mut [f32], _| {
                let mut pos = pos_clone.lock().unwrap();
                for frame in data.chunks_mut(channels) {
                    let sample = if *pos < samples_cb.len() {
                        let s = samples_cb[*pos];
                        *pos += 1;
                        s
                    } else {
                        done_clone.store(true, Ordering::Release);
                        0.0
                    };
                    for out in frame.iter_mut() {
                        *out = sample;
                    }
                }
            },
            err_fn,
            None,
        ),
        _ => return,
    };

    let Ok(stream) = stream else {
        return;
    };

    if stream.play().is_ok() {
        let max_wait = Duration::from_millis(duration_ms as u64 + 100);
        let start = std::time::Instant::now();
        while !done.load(Ordering::Acquire) && start.elapsed() < max_wait {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
