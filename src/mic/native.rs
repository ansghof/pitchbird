//! Desktop capture through cpal: the audio thread keeps the most recent window
//! of mono samples, the game reads it once per frame.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample};

use crate::pitch::window_len;

#[derive(Default)]
struct Shared {
    samples: VecDeque<f32>,
    error: Option<String>,
}

pub struct Microphone {
    /// Capture stops when the stream is dropped.
    _stream: cpal::Stream,
    sample_rate: u32,
    shared: Arc<Mutex<Shared>>,
}

impl Microphone {
    /// Starts recording from the system's default input device.
    pub fn open() -> Result<Self, String> {
        let device = cpal::default_host()
            .default_input_device()
            .ok_or("kein Eingabegerät gefunden")?;
        let config = device.default_input_config().map_err(|e| e.to_string())?;
        let sample_rate = config.sample_rate();
        let shared = Arc::new(Mutex::new(Shared::default()));

        let format = config.sample_format();
        let config = config.config();
        let stream = match format {
            SampleFormat::F32 => build::<f32>(&device, config, shared.clone()),
            SampleFormat::F64 => build::<f64>(&device, config, shared.clone()),
            SampleFormat::I16 => build::<i16>(&device, config, shared.clone()),
            SampleFormat::I24 => build::<cpal::I24>(&device, config, shared.clone()),
            SampleFormat::I32 => build::<i32>(&device, config, shared.clone()),
            SampleFormat::U16 => build::<u16>(&device, config, shared.clone()),
            other => return Err(format!("Sampleformat {other} wird nicht unterstützt")),
        }?;
        stream.play().map_err(|e| e.to_string())?;

        Ok(Self {
            _stream: stream,
            sample_rate,
            shared,
        })
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Copies the latest full analysis window into `out`. Returns `false` while
    /// not enough audio has arrived yet.
    pub fn read_latest(&self, out: &mut Vec<f32>) -> bool {
        let Ok(shared) = self.shared.lock() else {
            return false;
        };
        if shared.samples.len() < window_len(self.sample_rate) {
            return false;
        }
        out.clear();
        out.extend(shared.samples.iter().copied());
        true
    }

    /// Why recording stopped working, if it did.
    pub fn error(&self) -> Option<String> {
        self.shared.lock().ok()?.error.clone()
    }
}

fn build<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    shared: Arc<Mutex<Shared>>,
) -> Result<cpal::Stream, String>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels);
    let window = window_len(config.sample_rate);
    let on_error = shared.clone();
    device
        .build_input_stream(
            config,
            move |data: &[T], _: &cpal::InputCallbackInfo| {
                let Ok(mut shared) = shared.lock() else {
                    return;
                };
                // The first channel is enough for a single voice.
                for frame in data.chunks(channels) {
                    shared
                        .samples
                        .push_back(<f32 as FromSample<T>>::from_sample_(frame[0]));
                }
                let excess = shared.samples.len().saturating_sub(window);
                shared.samples.drain(..excess);
            },
            move |error: cpal::Error| {
                // These are hiccups; the stream keeps running.
                if matches!(
                    error.kind(),
                    ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged
                ) {
                    return;
                }
                if let Ok(mut shared) = on_error.lock() {
                    shared.samples.clear();
                    shared.error = Some(error.to_string());
                }
            },
            None,
        )
        .map_err(|e| e.to_string())
}
