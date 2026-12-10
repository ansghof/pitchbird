//! Browser capture: `getUserMedia` feeds an `AnalyserNode`, which always holds
//! the most recent window of samples.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AnalyserNode, AudioContext, MediaStream, MediaStreamConstraints};

use crate::pitch::window_len;

#[derive(Default)]
struct Shared {
    /// Set once the player has allowed microphone access.
    connected: bool,
    error: Option<String>,
}

pub struct Microphone {
    context: AudioContext,
    analyser: AnalyserNode,
    shared: Rc<RefCell<Shared>>,
}

impl Microphone {
    /// Asks the browser for the microphone. Recording starts once the player
    /// agrees; until then `read_latest` returns `false`.
    pub fn open() -> Result<Self, String> {
        let context = AudioContext::new().map_err(describe)?;
        let analyser = context.create_analyser().map_err(describe)?;
        analyser.set_fft_size(window_len(context.sample_rate() as u32) as u32);

        // Voice processing meant for calls distorts sung pitches.
        let audio = js_sys::Object::new();
        for key in ["echoCancellation", "noiseSuppression", "autoGainControl"] {
            js_sys::Reflect::set(&audio, &key.into(), &false.into()).map_err(describe)?;
        }
        let constraints = MediaStreamConstraints::new();
        constraints.set_audio(&audio);

        let request = web_sys::window()
            .ok_or("kein Browserfenster")?
            .navigator()
            .media_devices()
            .map_err(describe)?
            .get_user_media_with_constraints(&constraints)
            .map_err(describe)?;

        let shared = Rc::new(RefCell::new(Shared::default()));
        let (ctx, node, state) = (context.clone(), analyser.clone(), shared.clone());
        wasm_bindgen_futures::spawn_local(async move {
            let connected = async {
                let stream: MediaStream = JsFuture::from(request).await?.dyn_into()?;
                ctx.create_media_stream_source(&stream)?
                    .connect_with_audio_node(&node)?;
                // Browsers may create the context suspended.
                JsFuture::from(ctx.resume()?).await
            }
            .await;
            match connected {
                Ok(_) => state.borrow_mut().connected = true,
                Err(error) => state.borrow_mut().error = Some(describe(error)),
            }
        });

        Ok(Self {
            context,
            analyser,
            shared,
        })
    }

    pub fn sample_rate(&self) -> u32 {
        self.context.sample_rate() as u32
    }

    /// Copies the latest analysis window into `out`.
    pub fn read_latest(&self, out: &mut Vec<f32>) -> bool {
        if !self.shared.borrow().connected {
            return false;
        }
        out.resize(self.analyser.fft_size() as usize, 0.0);
        self.analyser.get_float_time_domain_data(out);
        true
    }

    /// Why recording does not work, if it does not.
    pub fn error(&self) -> Option<String> {
        self.shared.borrow().error.clone()
    }
}

fn describe(error: JsValue) -> String {
    js_sys::Reflect::get(&error, &"message".into())
        .ok()
        .and_then(|message| message.as_string())
        .unwrap_or_else(|| format!("{error:?}"))
}
