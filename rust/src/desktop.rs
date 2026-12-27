// HIGH OFFICE — the Windows program: window + OpenGL context (winit/glutin), femtovg canvas, input, frame loop,
// and a scripted screenshot mode used for automated playtests.
use std::num::NonZeroU32;
use std::time::Instant;

use femtovg::renderer::OpenGl;
use femtovg::Canvas;
use glutin::config::ConfigTemplateBuilder;
use glutin::context::{ContextAttributesBuilder, PossiblyCurrentContext};
use glutin::display::GetGlDisplay;
use glutin::prelude::*;
use glutin::surface::{Surface, SurfaceAttributesBuilder, SwapInterval, WindowSurface};
use glutin_winit::DisplayBuilder;
use raw_window_handle::HasWindowHandle;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::Window;

use crate::gfx::{Ctx, Fonts};
use crate::{audio, fighter, game, gfx, input, stash, H, W};

/// Command-line options for automated testing: `--shot out.png --frames 120 --fight 3 --auto`.
#[derive(Default, Clone)]
pub struct Opts { pub shot: Option<String>, pub frames: u32, pub fight: Option<usize>, pub auto: bool, pub state: Option<String>, pub fin: Option<String>, pub taps: Vec<(u32, input::A)>, pub garage: Option<String>, pub sheet: Option<String>, pub burst: Option<(u32, u32)>,
    pub net: Option<String>, pub net_ticks: Option<u32>, pub bot: Option<u64>, pub loss: f32, pub dt: Option<f32>, pub poke: Option<u32>, pub weak: bool, pub net_at: u32, pub size: Option<(u32, u32)> }

struct Gfx { context: PossiblyCurrentContext, surface: Surface<WindowSurface>, window: Window, ctx: Ctx }

struct App { gfx: Option<Gfx>, game: game::Game, pads: Option<gilrs::Gilrs>, last: Instant, frame: u32, opts: Opts, started: bool,
    cursor: (f32, f32), focused: bool, locked: bool, net_tail: u32 }

fn load_fonts(cv: &mut Canvas<OpenGl>) -> Fonts {
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into()) + "\\Fonts\\";
    let mut get = |names: &[&str]| -> Option<femtovg::FontId> {
        for n in names { if let Ok(id) = cv.add_font(format!("{dir}{n}")) { return Some(id); } }
        None
    };
    let body = get(&["segoeui.ttf", "arial.ttf"]).expect("no body font found in Windows\\Fonts");
    let display = get(&["bahnschrift.ttf", "impact.ttf", "arialbd.ttf"]).unwrap_or(body);
    let body_bold = get(&["segoeuib.ttf", "arialbd.ttf"]).unwrap_or(body);
    let body_italic = get(&["segoeuii.ttf", "ariali.ttf"]).unwrap_or(body);
    let body_bold_italic = get(&["segoeuiz.ttf", "arialbi.ttf"]).unwrap_or(body_bold);
    let symbol = get(&["seguisym.ttf"]);
    let emoji = get(&["seguiemj.ttf"]);
    Fonts { display, body, body_bold, body_italic, body_bold_italic, symbol, emoji }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.gfx.is_some() { return; }
        let attrs = Window::default_attributes()
            .with_inner_size(self.opts.size.map(|(w, h)| PhysicalSize::new(w, h)).unwrap_or(PhysicalSize::new(W as u32, H as u32)))
            .with_min_inner_size(PhysicalSize::new(640u32, 360u32))
            .with_title("HIGH OFFICE: The Mancave Ladder")
            .with_active(self.opts.shot.is_none()); // test windows do not steal focus
        let template = ConfigTemplateBuilder::new().with_alpha_size(8).with_stencil_size(8);
        let (window, cfg) = DisplayBuilder::new()
            .with_window_attributes(Some(attrs))
            .build(el, template, |cs| cs.reduce(|a, b| if b.num_samples() > a.num_samples() && b.num_samples() <= 4 { b } else { a }).unwrap())
            .expect("no OpenGL config");
        let window = window.expect("window");
        let display = cfg.display();
        let rwh = window.window_handle().unwrap().as_raw();
        let cattrs = ContextAttributesBuilder::new().build(Some(rwh));
        let not_current = unsafe { display.create_context(&cfg, &cattrs).expect("gl context") };
        let size = window.inner_size();
        let sattrs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            rwh, NonZeroU32::new(size.width.max(1)).unwrap(), NonZeroU32::new(size.height.max(1)).unwrap());
        let surface = unsafe { display.create_window_surface(&cfg, &sattrs).expect("surface") };
        let context = not_current.make_current(&surface).expect("make current");
        let _ = surface.set_swap_interval(&context, if self.opts.shot.is_some() { SwapInterval::DontWait } else { SwapInterval::Wait(NonZeroU32::new(1).unwrap()) });
        let renderer = unsafe { OpenGl::new_from_function_cstr(|s| display.get_proc_address(s).cast()) }.expect("renderer");
        let mut cv = Canvas::new(renderer).expect("canvas");
        let fonts = load_fonts(&mut cv);
        let mut ctx = Ctx::new(cv, fonts);
        ctx.gl = Some(std::rc::Rc::new(unsafe { glow::Context::from_loader_function_cstr(|s| display.get_proc_address(s).cast()) }));
        self.gfx = Some(Gfx { context, surface, window, ctx });
        self.last = Instant::now();
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: winit::window::WindowId, ev: WindowEvent) {
        match ev {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => {
                if let Some(g) = &self.gfx {
                    g.surface.resize(&g.context, NonZeroU32::new(s.width.max(1)).unwrap(), NonZeroU32::new(s.height.max(1)).unwrap());
                }
            }
            WindowEvent::CursorMoved { .. } | WindowEvent::MouseInput { .. } | WindowEvent::KeyboardInput { .. } | WindowEvent::Focused(_) if self.opts.shot.is_some() => {} // tests ignore the real mouse and keyboard
            WindowEvent::Focused(f) => { self.focused = f; if !f { self.game.input.blur(); self.game.focus_lost(); } }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    let down = event.state == ElementState::Pressed;
                    if down && !event.repeat {
                        match k {
                            winit::keyboard::KeyCode::KeyM => self.game.toggle_mute(),
                            winit::keyboard::KeyCode::F11 => if let Some(g) = &self.gfx {
                                let fs = g.window.fullscreen().is_some();
                                g.window.set_fullscreen(if fs { None } else { Some(winit::window::Fullscreen::Borderless(None)) });
                            },
                            _ => {}
                        }
                    }
                    self.game.input.key_event(k, down, event.repeat);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(g) = &self.gfx {
                    let (ox, oy, s) = g.ctx.letterbox();
                    self.cursor = ((position.x as f32 - ox) / s, (position.y as f32 - oy) / s);
                    if !self.game.wants_mouse_lock() { self.game.pointer_move(self.cursor.0, self.cursor.1); }
                }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: winit::event::MouseButton::Left, .. } => {
                if self.game.wants_mouse_lock() { self.game.input.click(); } else { self.game.pointer_down(self.cursor.0, self.cursor.1); }
            }
            WindowEvent::MouseInput { state: ElementState::Released, button: winit::event::MouseButton::Left, .. } => self.game.input.release(),
            WindowEvent::RedrawRequested => self.redraw(el),
            _ => {}
        }
    }

    /// Relative mouse motion drives the first-person camera.
    fn device_event(&mut self, _el: &ActiveEventLoop, _id: winit::event::DeviceId, ev: winit::event::DeviceEvent) {
        if let winit::event::DeviceEvent::MouseMotion { delta } = ev { if self.locked { self.game.input.mouse_motion(delta.0 as f32, delta.1 as f32); } }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        // a minimised window gets no redraws: keep a LAN match alive anyway
        if self.game.net_locked() && self.gfx.as_ref().and_then(|g| g.window.is_minimized()).unwrap_or(false) { std::thread::sleep(std::time::Duration::from_millis(8)); self.redraw(el); return; }
        if let Some(g) = &self.gfx { g.window.request_redraw(); }
    }
}

impl App {
    /// Capture and hide the pointer while the garage camera owns it; give it back otherwise.
    fn sync_mouse(&mut self) {
        let want = self.focused && self.opts.shot.is_none() && self.game.wants_mouse_lock();
        if want == self.locked { return; }
        let Some(g) = &self.gfx else { return };
        use winit::window::CursorGrabMode::*;
        if want { let _ = g.window.set_cursor_grab(Locked).or_else(|_| g.window.set_cursor_grab(Confined)); } else { let _ = g.window.set_cursor_grab(None); }
        g.window.set_cursor_visible(!want);
        self.locked = want;
    }
    /// actions held on any connected gamepad (buttons + left stick / d-pad)
    fn pads(&mut self) -> [bool; input::NA] {
        let mut now = [false; input::NA];
        let Some(gi) = self.pads.as_mut() else { return now };
        while gi.next_event().is_some() {}
        let dz = |v: f32| if v.abs() < 0.15 { 0.0 } else { v };
        self.game.input.pad_look = (0.0, 0.0); self.game.input.pad_move = (0.0, 0.0);
        for (_, pad) in gi.gamepads() {
            for b in [gilrs::Button::South, gilrs::Button::East, gilrs::Button::West, gilrs::Button::North, gilrs::Button::LeftTrigger,
                gilrs::Button::RightTrigger, gilrs::Button::LeftTrigger2, gilrs::Button::RightTrigger2, gilrs::Button::Select, gilrs::Button::Start,
                gilrs::Button::LeftThumb, gilrs::Button::RightThumb, gilrs::Button::DPadUp, gilrs::Button::DPadDown, gilrs::Button::DPadLeft,
                gilrs::Button::DPadRight] {
                if pad.is_pressed(b) { for &a in input::pad_button(b) { now[a as usize] = true; } }
            }
            let ax = pad.value(gilrs::Axis::LeftStickX);
            let ay = pad.value(gilrs::Axis::LeftStickY);
            let i = &mut self.game.input;
            i.pad_move = (i.pad_move.0 + dz(ax), i.pad_move.1 + dz(ay));
            i.pad_look = (i.pad_look.0 + dz(pad.value(gilrs::Axis::RightStickX)), i.pad_look.1 - dz(pad.value(gilrs::Axis::RightStickY)));
            if ax < -0.5 { now[input::A::Left as usize] = true; }
            if ax > 0.5 { now[input::A::Right as usize] = true; }
            if ay > 0.6 { now[input::A::Up as usize] = true; }
            if ay < -0.6 { now[input::A::Down as usize] = true; }
        }
        now
    }

    fn redraw(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        let mut dt = (now - self.last).as_secs_f32().min(0.05);
        if self.opts.shot.is_some() { dt = self.opts.dt.unwrap_or(1.0 / 60.0); }
        self.last = now;
        self.frame += 1;
        if !self.started {
            self.started = true;
            if let Some(n) = self.opts.fight {
                self.game.ladder_index = n.min(19);
                self.game.start_fight();
                if self.opts.auto { // let the AI drive player 1 too (automated playtests)
                    let diff = self.game.settings.difficulty;
                    let f = &mut self.game.fs[0];
                    f.ctrl = fighter::Ctrl::Ai; f.ai = Some(Box::new(fighter::Ai::new(12, diff)));
                }
            }
            if let Some(id) = &self.opts.fin { // test: one hit from winning the match, then auto-pick this finisher
                self.game.wins = [1, 0];
                if self.game.fs.len() == 2 { self.game.fs[1].hp = 1.0; }
                self.game.fin.force = stash::intern(id);
            }
            if let Some(s) = &self.opts.state {
                let s: &'static str = Box::leak(s.clone().into_boxed_str());
                if s == "garage" { self.game.garage_script = self.opts.garage.clone(); self.game.open_garage = true; } else { self.game.set_state(s); }
            }
        }
            if let Some(n) = self.opts.net.as_ref().filter(|_| self.frame == self.opts.net_at.max(1)) { // --net host | join: straight into a LAN match (two-instance tests)
                self.game.net_open();
                let t = &mut self.game.net; t.loss = self.opts.loss; t.bot = self.opts.bot; t.stop_at = self.opts.net_ticks; t.poke = self.opts.poke; t.weak = self.opts.weak;
                if n == "host" { self.game.net_host(); } else { self.game.net_join(None); }
            }
        for (fr, a) in self.opts.taps.clone() { if fr == self.frame { self.game.input.tap(a); } }
        let pads = self.pads();
        self.sync_mouse();
        let Some(g) = self.gfx.as_mut() else { return };
        let size = g.window.inner_size();
        let c = &mut g.ctx;
        c.begin_frame(size.width, size.height, W, H);
        // screenshots: only the last moments need drawing (the camera and cloth settle in half a second)
        let title = self.opts.state.as_deref() == Some("title"); let left = self.opts.frames.saturating_sub(self.frame);
        let seen = match self.opts.burst { Some((n, s)) if s > 6 && title => left / s < n && (left % s) < 6, b => left <= 24 + b.map(|(n, s)| n * s).unwrap_or(0) };
        if self.opts.shot.is_some() && self.opts.net.is_none() && self.opts.garage.is_none() && (self.opts.state.is_none() || title) && self.frame > 4 && !seen { self.game.frame_unseen(dt, pads); } else { self.game.frame(c, dt, pads); }
        if let Some(s) = &self.opts.sheet { pose_sheet(c, s, self.game.t); }
        c.end_frame();
        if let Some(path) = &self.opts.shot {
            let net_done = self.opts.net_ticks.map(|n| self.game.net.tick >= n);
            if net_done == Some(true) { self.net_tail += 1; }
            if net_done.map(|_| self.net_tail > 240 || self.frame > 400_000).unwrap_or(self.frame >= self.opts.frames.max(2)) {
                if self.opts.net.is_some() { let _ = std::fs::write(format!("{path}.log"), format!("desyncs {}\n{}\n", self.game.net.desyncs, self.game.net.log.join("\n"))); }
                save_shot(c, path);
                el.exit();
            } else if let Some((n, step)) = self.opts.burst { // the n frames before the last one, `step` apart: path.0.png, path.1.png ...
                let left = self.opts.frames.saturating_sub(self.frame);
                if left % step == 0 && left / step <= n { save_shot(c, &format!("{path}.{}.png", n - left / step)); }
            }
        }
        g.surface.swap_buffers(&g.context).expect("swap");
        if self.game.quit { el.exit(); }
    }
}

fn save_shot(c: &mut Ctx, path: &str) {
    let res = c.cv.screenshot().map_err(|e| format!("{e:?}")).and_then(|img| {
        let (buf, w, h) = img.into_contiguous_buf();
        let bytes: Vec<u8> = buf.iter().flat_map(|p| [p.r, p.g, p.b, 255]).collect();
        let im = femtovg::img::RgbaImage::from_raw(w as u32, h as u32, bytes).ok_or("raw")?;
        im.save_with_format(path, femtovg::img::ImageFormat::Png).map_err(|e| format!("{e:?} ({w}x{h})"))
    });
    if let Err(e) = res { let _ = std::fs::write(format!("{path}.err.txt"), e); }
}

pub fn run() {
    let mut opts = Opts::default();
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--shot" => { opts.shot = args.get(i + 1).cloned(); i += 1; }
            "--frames" => { opts.frames = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(60); i += 1; }
            "--fight" => { opts.fight = args.get(i + 1).and_then(|s| s.parse().ok()); i += 1; }
            "--state" => { opts.state = args.get(i + 1).cloned(); i += 1; }
            "--auto" => opts.auto = true,
            "--fin" => { opts.fin = args.get(i + 1).cloned(); i += 1; }
            "--tap" => { // --tap 200:moves,230:down  (frame:action) for scripted UI tests
                for part in args.get(i + 1).map(|s| s.as_str()).unwrap_or("").split(',') {
                    if let Some((fr, a)) = part.split_once(':') {
                        if let (Ok(fr), Some(a)) = (fr.parse::<u32>(), input::ALL.iter().find(|x| x.name() == a)) { opts.taps.push((fr, *a)); }
                    }
                }
                i += 1;
            }
            "--garage" => { opts.garage = args.get(i + 1).cloned(); i += 1; } // --state garage --garage "enter;use acid;step 100"
            "--burst" => { opts.burst = args.get(i + 1).and_then(|s| s.split_once('x')).and_then(|(a, b)| Some((a.parse().ok()?, b.parse::<u32>().ok()?.max(1)))); i += 1; } // --burst 12x4
            "--sheet" => { opts.sheet = args.get(i + 1).cloned(); i += 1; } // --sheet jab,cross,kick: one row per animation, for checking poses by eye
            "--net" => { opts.net = args.get(i + 1).cloned(); i += 1; }
            "--netticks" => { opts.net_ticks = args.get(i + 1).and_then(|s| s.parse().ok()); i += 1; }
            "--bot" => { opts.bot = args.get(i + 1).and_then(|s| s.parse().ok()); i += 1; }
            "--netloss" => { opts.loss = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(0.0); i += 1; }
            "--netweak" => opts.weak = true,
            "--size" => { opts.size = args.get(i + 1).and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))); i += 1; } // --size 1920x1080
            "--netat" => { opts.net_at = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(1); i += 1; }
            "--dt" => { opts.dt = args.get(i + 1).and_then(|s| s.parse().ok()); i += 1; }
            "--netpoke" => { opts.poke = args.get(i + 1).and_then(|s| s.parse().ok()); i += 1; }
            "--seed" => { if let Some(s) = args.get(i + 1).and_then(|s| s.parse().ok()) { gfx::seed_rng(s); } i += 1; }
            _ => {}
        }
        i += 1;
    }
    let el = EventLoop::new().expect("event loop");
    el.set_control_flow(ControlFlow::Poll);
    if let Some(i) = args.iter().position(|a| a == "--audiotest") { // --audiotest out_prefix: render each track to WAV
        let pre = args.get(i + 1).cloned().unwrap_or_else(|| "audiotest".into());
        let mut rep = String::new();
        for tr in ["menu", "fight", "boss", "victory", "garage0", "garage1", "garage2"] {
            let (pk, rms) = audio::render_offline(tr, 8.0, &format!("{pre}_{tr}.wav"));
            rep += &format!("{tr}: peak {pk:.3} rms {rms:.3}\n");
        }
        let _ = std::fs::write(format!("{pre}_report.txt"), rep);
        return;
    }
    if opts.shot.is_some() { game::TEST_MODE.store(true, std::sync::atomic::Ordering::Relaxed); }
    let game = game::Game::new();
    if opts.shot.is_none() { audio::init(game.settings.muted); }
    let mut app = App { gfx: None, game, pads: if opts.shot.is_some() { None } else { gilrs::Gilrs::new().ok() }, last: Instant::now(), frame: 0, opts, started: false,
        cursor: (0.0, 0.0), focused: true, locked: false, net_tail: 0 };
    el.run_app(&mut app).expect("run");
}

/// Every named animation as a row of evenly spaced frames. "3:jab" draws ladder opponent 3 instead of the player.
fn pose_sheet(c: &mut Ctx, list: &str, time: f32) {
    c.reset_transform();
    c.fill_style("#8a93a6"); c.fill_rect(0.0, 0.0, W, H);
    let names: Vec<&str> = list.split(',').collect();
    let (rows, cols) = (names.len() as f32, 10);
    let rh = H / rows; let sc = (rh / 300.0).min(0.9);
    for (r, n) in names.iter().enumerate() {
        let (who, name) = n.split_once(':').and_then(|(a, b)| a.parse::<usize>().ok().map(|i| (Some(i), b))).unwrap_or((None, n));
        let def = who.and_then(|i| crate::roster::ladder().get(i)).unwrap_or(&crate::roster::roster().player);
        let y = (r as f32 + 1.0) * rh - 24.0 * sc;
        c.stroke_style("#5c6476"); c.line_width(1.0); c.begin_path(); c.move_to(0.0, y); c.line_to(W, y); c.stroke();
        for i in 0..cols {
            let t = i as f32 / (cols - 1) as f32;
            let x = (i as f32 + 0.45) * W / cols as f32;
            crate::roster::draw_fighter(c, def, name, t, time, x, y, sc, 1.0, &crate::roster::DrawOpts::default());
        }
        c.font("600 14px Arial"); c.text_align("left"); c.fill_style("#10131a"); c.fill_text(name, 6.0, r as f32 * rh + 16.0);
    }
}
