// HIGH OFFICE — input: keyboard + gamepad mapped to game actions, with a press history for
// motion inputs (the JS `Input` object, ported).
use crate::plat::KeyCode;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum A { Left, Right, Up, Down, Punch, Kick, Block, Special, Super, Stash, Throw, Taunt, Moves, Confirm, Back, Pause }
pub const NA: usize = 16;
pub const ALL: [A; NA] = [A::Left, A::Right, A::Up, A::Down, A::Punch, A::Kick, A::Block, A::Special, A::Super, A::Stash, A::Throw, A::Taunt, A::Moves, A::Confirm, A::Back, A::Pause];

impl A {
    pub fn name(self) -> &'static str {
        match self {
            A::Left => "left", A::Right => "right", A::Up => "up", A::Down => "down", A::Punch => "punch", A::Kick => "kick",
            A::Block => "block", A::Special => "special", A::Super => "super", A::Stash => "stash", A::Throw => "throw",
            A::Taunt => "taunt", A::Moves => "moves", A::Confirm => "confirm", A::Back => "back", A::Pause => "pause",
        }
    }
    pub fn from_index(i: usize) -> A { ALL[i.min(NA - 1)] }
}

/// The keyboard map from the browser version (KEYMAP), by physical key.
pub fn keymap(k: KeyCode) -> &'static [A] {
    use KeyCode::*;
    match k {
        ArrowLeft | KeyA => &[A::Left],
        ArrowRight | KeyD => &[A::Right],
        ArrowUp | KeyW | Space => &[A::Up],
        ArrowDown | KeyS => &[A::Down],
        KeyJ | KeyZ => &[A::Punch],
        KeyK | KeyX => &[A::Kick],
        KeyL | KeyC | ShiftLeft | ShiftRight => &[A::Block],
        KeyU | KeyV => &[A::Special],
        KeyI | KeyB => &[A::Super],
        KeyE | KeyN => &[A::Stash],
        KeyO => &[A::Throw],
        KeyT => &[A::Taunt],
        Tab | KeyH => &[A::Moves],
        Enter | NumpadEnter => &[A::Confirm],
        Escape | Backspace => &[A::Back],
        KeyP => &[A::Pause],
        _ => &[],
    }
}

/// `held`: every action that was down at the moment of the press, so ↓+J stays ↓+J even if ↓ is let go during a freeze frame.
#[derive(Clone, Copy, Debug)]
pub struct Press { pub a: A, pub t: f32, pub held: u16 }
impl Press { pub fn with(&self, a: A) -> bool { self.held & (1 << a as u16) != 0 } }

#[derive(Default, Clone)]
pub struct Input {
    key: [bool; NA],
    virt: [bool; NA],
    pad: [bool; NA],
    pad_prev: [bool; NA],
    queue: Vec<A>,
    pressed: [bool; NA],
    pub history: Vec<Press>,
    pub any_key_this_frame: bool,
    // first-person extras (the garage): raw key presses, relative mouse motion, clicks and analog sticks
    raw_q: Vec<KeyCode>, pub keys: Vec<KeyCode>,
    mouse_acc: (f32, f32), pub mouse: (f32, f32),
    click_q: bool, pub mouse_click: bool, pub mouse_held: bool,
    pub pad_look: (f32, f32), pub pad_move: (f32, f32),
}

impl Input {
    pub fn down(&self, a: A) -> bool { let i = a as usize; self.key[i] || self.virt[i] || self.pad[i] }
    pub fn pressed(&self, a: A) -> bool { self.pressed[a as usize] }
    pub fn any_pressed(&self) -> bool { self.pressed.iter().any(|p| *p) }
    pub fn set_virtual(&mut self, a: A, on: bool) { if on && !self.virt[a as usize] { self.queue.push(a); } self.virt[a as usize] = on; }
    pub fn tap(&mut self, a: A) { self.queue.push(a); }
    /// Lenient motion check: the listed presses in order within `win` seconds (others may be between).
    pub fn seq(&self, list: &[A], win: f32, now: f32) -> bool {
        seq_in(&self.history, list, win, now)
    }
    pub fn clear_history(&mut self) { self.history.clear(); }
    pub fn key_event(&mut self, k: KeyCode, down: bool, repeat: bool) {
        if down && !repeat { self.raw_q.push(k); }
        for &a in keymap(k) {
            if down && !repeat { self.queue.push(a); }
            self.key[a as usize] = down;
        }
    }
    pub fn mouse_motion(&mut self, dx: f32, dy: f32) { self.mouse_acc.0 += dx; self.mouse_acc.1 += dy; }
    pub fn click(&mut self) { self.click_q = true; self.mouse_held = true; }
    pub fn release(&mut self) { self.mouse_held = false; }
    pub fn blur(&mut self) { self.key = [false; NA]; self.virt = [false; NA]; self.mouse_held = false; }
    /// Forget key presses the game has not seen yet.
    pub fn drop_presses(&mut self) { self.queue.clear(); self.raw_q.clear(); self.click_q = false; }
    /// `pads_now`: actions held on any gamepad this frame.
    pub fn begin_frame(&mut self, t: f32, pads_now: [bool; NA]) {
        for i in 0..NA { if pads_now[i] && !self.pad_prev[i] { self.queue.push(A::from_index(i)); } }
        self.keys = std::mem::take(&mut self.raw_q);
        self.mouse = std::mem::take(&mut self.mouse_acc);
        self.mouse_click = std::mem::take(&mut self.click_q);
        self.pad_prev = pads_now;
        self.pad = pads_now;
        self.pressed = [false; NA];
        let held = self.held_mask();
        for a in self.queue.drain(..) {
            self.pressed[a as usize] = true;
            self.history.push(Press { a, t, held: held | 1 << a as u16 });
        }
        if self.history.len() > 40 { let n = self.history.len() - 40; self.history.drain(0..n); }
    }
    /// Drive this controller from recorded masks (LAN lockstep) instead of a device.
    pub fn feed(&mut self, held: u16, pressed: u16, t: f32) {
        for i in 0..NA { self.key[i] = held & (1 << i) != 0; self.pressed[i] = pressed & (1 << i) != 0; if self.pressed[i] { self.history.push(Press { a: A::from_index(i), t, held: held | pressed }); } }
        if self.history.len() > 40 { let n = self.history.len() - 40; self.history.drain(0..n); }
    }
    /// Every action held right now (for sending to a LAN peer).
    pub fn held_mask(&self) -> u16 { let mut m = 0u16; for i in 0..NA { if self.down(A::from_index(i)) { m |= 1 << i; } } m }
    pub fn pressed_mask(&self) -> u16 { let mut m = 0u16; for i in 0..NA { if self.pressed[i] { m |= 1 << i; } } m }
}

pub fn seq_in(h: &[Press], list: &[A], win: f32, now: f32) -> bool {
    let mut i = list.len() as i32 - 1;
    for p in h.iter().rev() {
        if i < 0 { break; }
        if now - p.t > win { break; }
        if p.a == list[i as usize] { i -= 1; }
    }
    i < 0
}

/// A controller as seen by a fighter: the local keyboard/pad, or a LAN peer's inputs.
#[derive(Default, Clone)]
pub struct Remote {
    pub held: u16,
    pub pressed: u16,
    pub history: Vec<Press>,
}
impl Remote {
    pub fn down(&self, a: A) -> bool { self.held & (1 << a as u16) != 0 }
    pub fn pressed(&self, a: A) -> bool { self.pressed & (1 << a as u16) != 0 }
    /// Feed one frame of the peer's input.
    pub fn feed(&mut self, held: u16, pressed: u16, t: f32) {
        self.held = held;
        self.pressed |= pressed;
        for i in 0..NA { if pressed & (1 << i) != 0 { self.history.push(Press { a: A::from_index(i), t, held: held | pressed }); } }
        if self.history.len() > 40 { let n = self.history.len() - 40; self.history.drain(0..n); }
    }
    pub fn end_frame(&mut self) { self.pressed = 0; }
}

/// The same buttons by their number in the browser's standard gamepad layout.
#[cfg(target_arch = "wasm32")]
pub fn pad_index(b: usize) -> &'static [A] {
    match b {
        0 => &[A::Kick, A::Confirm], 1 => &[A::Block, A::Back], 2 => &[A::Punch], 3 => &[A::Special],
        4 => &[A::Stash], 5 => &[A::Super], 6 => &[A::Block], 7 => &[A::Throw], 8 => &[A::Moves], 9 => &[A::Pause, A::Confirm],
        10 => &[A::Taunt], 11 => &[A::Super], 12 => &[A::Up], 13 => &[A::Down], 14 => &[A::Left], 15 => &[A::Right], _ => &[],
    }
}
/// Gamepad buttons (standard mapping) -> actions, as in the browser version.
#[cfg(not(target_arch = "wasm32"))]
pub fn pad_button(b: gilrs::Button) -> &'static [A] {
    use gilrs::Button::*;
    match b {
        South => &[A::Kick, A::Confirm],
        East => &[A::Block, A::Back],
        West => &[A::Punch],
        North => &[A::Special],
        LeftTrigger => &[A::Stash],
        RightTrigger => &[A::Super],
        LeftTrigger2 => &[A::Block],
        RightTrigger2 => &[A::Throw],
        Select => &[A::Moves],
        Start => &[A::Pause, A::Confirm],
        LeftThumb => &[A::Taunt],
        RightThumb => &[A::Super],
        DPadUp => &[A::Up],
        DPadDown => &[A::Down],
        DPadLeft => &[A::Left],
        DPadRight => &[A::Right],
        _ => &[],
    }
}
