//! Microphone capture. Both back ends expose the same [`Microphone`] type:
//! `open`, `sample_rate`, `read_latest` and `error`.

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub use native::Microphone;

#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
pub use web::Microphone;
