// HIGH OFFICE: The Mancave Ladder — native Rust edition.
// The game is shared; `desktop` runs it as a Windows program and `web` runs it in a browser (WebAssembly).
#![windows_subsystem = "windows"]
#![allow(dead_code, clippy::too_many_arguments)]
mod anim;
mod audio;
mod cheats;
mod combat;
mod combat_draw;
mod fighter;
mod finishers;
mod game;
mod garage;
mod gfx;
mod input;
mod movelist;
mod net;
mod plat;
mod roster;
mod reel;
mod set3d;
mod stage;
mod stash;
mod ui;
mod view;
#[cfg(test)]
mod tests;
#[cfg(not(target_arch = "wasm32"))]
mod desktop;
#[cfg(target_arch = "wasm32")]
mod web;

pub const W: f32 = 1280.0;
pub const H: f32 = 720.0;

#[cfg(not(target_arch = "wasm32"))]
fn main() { desktop::run(); }
/// In a browser the page starts the game itself (web::boot).
#[cfg(target_arch = "wasm32")]
fn main() {}
