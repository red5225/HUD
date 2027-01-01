//! Horizon Visuals: modular client-side entity outlines for Horizon.

mod entities;
mod esp_hooks;
mod settings;

// The native project generator dispatches through `crate::hooks`.
pub(crate) use esp_hooks::hooks;
