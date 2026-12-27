// HIGH OFFICE — the browser front end. web/shell.js owns the page (canvas size, events, frame timer, sound
// output, on-screen buttons) and calls these functions; the game itself is the same code as the Windows program.
use std::cell::RefCell;

use femtovg::{renderer::OpenGl, Canvas};
use wasm_bindgen::prelude::*;

use crate::gfx::{Ctx, Fonts};
use crate::{audio, game, input, plat::KeyCode, H, W};

struct App { ctx: Ctx, game: game::Game, cursor: (f32, f32) }
thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }
fn with<R: Default>(f: impl FnOnce(&mut App) -> R) -> R { APP.with(|a| a.borrow_mut().as_mut().map(f).unwrap_or_default()) }

fn load_fonts(cv: &mut Canvas<OpenGl>) -> Result<Fonts, String> {
    let mut add = |b: &[u8]| cv.add_font_mem(b).map_err(|e| format!("font: {e:?}"));
    let display = add(include_bytes!("../assets/Bungee.ttf"))?;
    let body = add(include_bytes!("../assets/Barlow.ttf"))?;
    let symbol = add(include_bytes!("../assets/Symbols.ttf"))?;
    Ok(Fonts { display, body, body_bold: body, body_italic: body, body_bold_italic: body, symbol: Some(symbol), emoji: None })
}

/// Start the game on a canvas. `sample_rate` is the page's AudioContext rate.
#[wasm_bindgen]
pub fn boot(canvas: web_sys::HtmlCanvasElement, sample_rate: f32, garage: bool) -> Result<(), String> {
    std::panic::set_hook(Box::new(|i| web_sys::console::error_1(&i.to_string().into())));
    let renderer = OpenGl::new_from_html_canvas(&canvas).map_err(|e| format!("{e:?}"))?;
    let mut cv = Canvas::new(renderer).map_err(|e| format!("{e:?}"))?;
    let fonts = load_fonts(&mut cv)?;
    let mut ctx = Ctx::new(cv, fonts);
    // asking the canvas again returns the context femtovg already made, so the 3D garage can share its textures
    let gl = canvas.get_context("webgl2").ok().flatten().and_then(|c| c.dyn_into::<web_sys::WebGl2RenderingContext>().ok()).ok_or("no WebGL 2")?;
    ctx.gl = Some(std::rc::Rc::new(glow::Context::from_webgl2_context(gl)));
    let mut game = game::Game::new();
    crate::gfx::seed_rng(crate::plat::seed());
    audio::init(game.settings.muted, sample_rate);
    game.open_garage = garage;
    APP.with(|a| *a.borrow_mut() = Some(App { ctx, game, cursor: (0.0, 0.0) }));
    Ok(())
}

/// One frame. `w`, `h`: canvas size in pixels. `pads`: for every connected gamepad with the standard layout,
/// 17 button values then 4 stick axes.
#[wasm_bindgen]
pub fn frame(dt: f32, w: u32, h: u32, pads: &[f32]) {
    with(|a| {
        let mut now = [false; input::NA];
        let i = &mut a.game.input;
        i.pad_look = (0.0, 0.0); i.pad_move = (0.0, 0.0);
        let dz = |v: f32| if v.abs() < 0.15 { 0.0 } else { v };
        for p in pads.chunks_exact(21) {
            for (b, v) in p[..17].iter().enumerate() { if *v > 0.5 { for &x in input::pad_index(b) { now[x as usize] = true; } } }
            let (ax, ay) = (p[17], -p[18]); // browsers report "down" as positive
            i.pad_move = (i.pad_move.0 + dz(ax), i.pad_move.1 + dz(ay));
            i.pad_look = (i.pad_look.0 + dz(p[19]), i.pad_look.1 + dz(p[20]));
            if ax < -0.5 { now[input::A::Left as usize] = true; }
            if ax > 0.5 { now[input::A::Right as usize] = true; }
            if ay > 0.6 { now[input::A::Up as usize] = true; }
            if ay < -0.6 { now[input::A::Down as usize] = true; }
        }
        a.ctx.begin_frame(w, h, W, H);
        a.game.frame(&mut a.ctx, dt.clamp(0.0, 0.05), now);
        a.ctx.end_frame();
    })
}

/// A key went down or up. Returns true when the game uses that key (the page then stops the browser using it).
#[wasm_bindgen]
pub fn key(code: &str, down: bool, repeat: bool) -> bool {
    let Some(k) = KeyCode::from_code(code) else { return false };
    with(|a| {
        if down && !repeat && k == KeyCode::KeyM { a.game.toggle_mute(); }
        a.game.input.key_event(k, down, repeat);
        true
    })
}
/// Pointer position in canvas pixels.
#[wasm_bindgen]
pub fn pointer_move(x: f32, y: f32) {
    with(|a| {
        let (ox, oy, s) = a.ctx.letterbox();
        a.cursor = ((x - ox) / s, (y - oy) / s);
        if !a.game.wants_mouse_lock() { a.game.pointer_move(a.cursor.0, a.cursor.1); }
    })
}
#[wasm_bindgen]
pub fn pointer_down(x: f32, y: f32) {
    pointer_move(x, y);
    with(|a| if !a.game.wants_mouse_lock() { a.game.pointer_down(a.cursor.0, a.cursor.1); })
}
/// First-person camera: relative motion, and "use" clicks.
#[wasm_bindgen]
pub fn look(dx: f32, dy: f32) { with(|a| if a.game.wants_mouse_lock() { a.game.input.mouse_motion(dx, dy); }) }
#[wasm_bindgen]
pub fn use_click() { with(|a| if a.game.wants_mouse_lock() { a.game.input.click(); }) }
/// ...and letting go again (hold to aim, let go to throw).
#[wasm_bindgen]
pub fn use_release() { with(|a| a.game.input.release()) }
/// An on-screen button: `name` is an action name ("left", "punch", ...).
#[wasm_bindgen]
pub fn button(name: &str, on: bool) { with(|a| if let Some(x) = input::ALL.iter().find(|x| x.name() == name) { a.game.input.set_virtual(*x, on); }) }
/// The page lost focus, or the browser gave the mouse back.
#[wasm_bindgen]
pub fn focus_lost() { with(|a| { a.game.input.blur(); a.game.input.drop_presses(); a.game.focus_lost(); }) }
/// What is on screen, for the page: "garage" (walking around), "fight" (playing), or "menu".
#[wasm_bindgen]
pub fn mode() -> String {
    with(|a| if a.game.wants_mouse_lock() { "garage" } else if a.game.state == "fight" && !a.game.paused { "fight" } else { "menu" }.to_string())
}
/// Render the next block of mono sound.
#[wasm_bindgen]
pub fn sound(out: &mut [f32]) { audio::render_block(out); }
