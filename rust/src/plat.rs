// HIGH OFFICE — platform layer: the few things that differ between the Windows program and the browser build
// (clock, save files, key codes). Everything above this file is the same code on both.

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::path::PathBuf;
    pub use std::time::Instant;
    pub use winit::keyboard::KeyCode;

    /// %APPDATA%\HighOffice\<name>
    fn file(name: &str) -> Option<PathBuf> {
        let dir = PathBuf::from(std::env::var_os("APPDATA")?).join("HighOffice");
        let _ = std::fs::create_dir_all(&dir);
        Some(dir.join(name))
    }
    pub fn load(name: &str) -> Option<String> { std::fs::read_to_string(file(name)?).ok() }
    pub fn store(name: &str, text: &str) { if let Some(p) = file(name) { let _ = std::fs::write(p, text); } }
    /// A different odd number every run.
    pub fn seed() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7) | 1 }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use std::time::Duration;

    /// `std::time::Instant` does not exist in a browser: milliseconds from performance.now() stand in for it.
    #[derive(Clone, Copy, Debug)]
    pub struct Instant(f64);
    impl Instant {
        pub fn now() -> Instant { Instant(web_sys::window().and_then(|w| w.performance()).map(|p| p.now()).unwrap_or(0.0)) }
        pub fn elapsed(&self) -> Duration { Duration::from_secs_f64((Instant::now().0 - self.0).max(0.0) / 1000.0) }
    }

    fn storage() -> Option<web_sys::Storage> { web_sys::window()?.local_storage().ok().flatten() }
    pub fn load(name: &str) -> Option<String> { storage()?.get_item(&format!("HighOffice/{name}")).ok().flatten() }
    pub fn store(name: &str, text: &str) { if let Some(s) = storage() { let _ = s.set_item(&format!("HighOffice/{name}"), text); } }
    pub fn seed() -> u64 { (js_sys::Math::random() * (1u64 << 52) as f64) as u64 | 1 }

    macro_rules! keys { ($($k:ident)*) => {
        /// The physical keys the game knows, named as in KeyboardEvent.code (and in winit).
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
        pub enum KeyCode { $($k),* }
        impl KeyCode { pub fn from_code(s: &str) -> Option<KeyCode> { match s { $(stringify!($k) => Some(KeyCode::$k),)* _ => None } } }
    } }
    keys! { ArrowLeft ArrowRight ArrowUp ArrowDown KeyA KeyB KeyC KeyD KeyE KeyF KeyG KeyH KeyI KeyJ KeyK KeyL KeyM KeyN KeyO KeyP KeyQ KeyR KeyS KeyT KeyU KeyV KeyW KeyX KeyZ
        Space ShiftLeft ShiftRight Tab Enter NumpadEnter Escape Backspace Period NumpadDecimal
        Digit0 Digit1 Digit2 Digit3 Digit4 Digit5 Digit6 Digit7 Digit8 Digit9 }
}

pub use imp::*;

/// A note for whoever is looking at the console.
pub fn log(s: &str) {
    #[cfg(target_arch = "wasm32")] web_sys::console::warn_1(&s.into());
    #[cfg(not(target_arch = "wasm32"))] eprintln!("{s}");
}
