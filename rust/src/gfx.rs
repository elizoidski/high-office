// HIGH OFFICE — a Canvas-2D style drawing context on top of femtovg.
// The original game was written against the browser's CanvasRenderingContext2D; this
// keeps the same vocabulary (save/restore, beginPath, arc, fillStyle, globalAlpha,
// composite modes, gradients, text) so every draw routine ports line for line.
#![allow(dead_code)]
use femtovg::{
    renderer::OpenGl, Align, Baseline, BlendMode, Canvas, Color, CompositeOperation, FillRule, FontId,
    ImageFilter, ImageFlags, ImageId, LayerEffects, LineCap, LineJoin, Paint, Path, PixelFormat, RenderTarget,
    Transform2D,
};
use std::f32::consts::PI;

pub type Cv = Canvas<OpenGl>;
pub const TAU: f32 = PI * 2.0;

// ---------------------------------------------------------------- colors
pub fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color { Color::rgbaf(r / 255.0, g / 255.0, b / 255.0, a.clamp(0.0, 1.0)) }

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    let h = ((h % 360.0) + 360.0) % 360.0 / 360.0;
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);
    if s == 0.0 { return (l, l, l); }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |mut t: f32| {
        if t < 0.0 { t += 1.0 }
        if t > 1.0 { t -= 1.0 }
        if t < 1.0 / 6.0 { p + (q - p) * 6.0 * t } else if t < 0.5 { q } else if t < 2.0 / 3.0 { p + (q - p) * (2.0 / 3.0 - t) * 6.0 } else { p }
    };
    (f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0))
}

fn num(s: &str) -> f32 {
    let s = s.trim();
    if let Some(p) = s.strip_suffix('%') { return p.trim().parse::<f32>().unwrap_or(0.0) / 100.0; }
    s.trim_end_matches("deg").parse::<f32>().unwrap_or(0.0)
}

/// Parse a CSS colour: #rgb #rgba #rrggbb #rrggbbaa rgb() rgba() hsl() hsla() and a few names.
pub fn css(s: &str) -> Color {
    let s = s.trim();
    if let Some(h) = s.strip_prefix('#') {
        let v: Vec<u8> = h.chars().filter_map(|c| c.to_digit(16).map(|d| d as u8)).collect();
        return match v.len() {
            3 => Color::rgb(v[0] * 17, v[1] * 17, v[2] * 17),
            4 => Color::rgba(v[0] * 17, v[1] * 17, v[2] * 17, v[3] * 17),
            6 => Color::rgb(v[0] * 16 + v[1], v[2] * 16 + v[3], v[4] * 16 + v[5]),
            8 => Color::rgba(v[0] * 16 + v[1], v[2] * 16 + v[3], v[4] * 16 + v[5], v[6] * 16 + v[7]),
            _ => Color::black(),
        };
    }
    if let (Some(o), Some(c)) = (s.find('('), s.rfind(')')) {
        let name = s[..o].trim().to_ascii_lowercase();
        let parts: Vec<&str> = s[o + 1..c].split(|ch| ch == ',' || ch == '/' || ch == ' ').filter(|p| !p.trim().is_empty()).collect();
        let a = parts.get(3).map(|p| num(p)).unwrap_or(1.0);
        if name.starts_with("rgb") {
            let ch = |i: usize| parts.get(i).map(|p| { let p = p.trim(); if p.ends_with('%') { num(p) * 255.0 } else { num(p) } }).unwrap_or(0.0);
            return rgba(ch(0), ch(1), ch(2), a);
        }
        if name.starts_with("hsl") {
            let h = parts.first().map(|p| num(p)).unwrap_or(0.0);
            let sat = parts.get(1).map(|p| num(p)).unwrap_or(0.0);
            let l = parts.get(2).map(|p| num(p)).unwrap_or(0.0);
            let (r, g, b) = hsl_to_rgb(h, sat, l);
            return Color::rgbaf(r, g, b, a.clamp(0.0, 1.0));
        }
    }
    match s.to_ascii_lowercase().as_str() {
        "white" => Color::white(),
        "black" => Color::black(),
        "transparent" => Color::rgbaf(0.0, 0.0, 0.0, 0.0),
        "red" => Color::rgb(255, 0, 0),
        "green" => Color::rgb(0, 128, 0),
        "lime" => Color::rgb(0, 255, 0),
        "blue" => Color::rgb(0, 0, 255),
        "yellow" => Color::rgb(255, 255, 0),
        "orange" => Color::rgb(255, 165, 0),
        "gold" => Color::rgb(255, 215, 0),
        "cyan" | "aqua" => Color::rgb(0, 255, 255),
        "magenta" | "fuchsia" => Color::rgb(255, 0, 255),
        "purple" => Color::rgb(128, 0, 128),
        "pink" => Color::rgb(255, 192, 203),
        "gray" | "grey" => Color::rgb(128, 128, 128),
        "silver" => Color::rgb(192, 192, 192),
        "brown" => Color::rgb(165, 42, 42),
        "navy" => Color::rgb(0, 0, 128),
        "teal" => Color::rgb(0, 128, 128),
        "maroon" => Color::rgb(128, 0, 0),
        "olive" => Color::rgb(128, 128, 0),
        "beige" => Color::rgb(245, 245, 220),
        "tan" => Color::rgb(210, 180, 140),
        "crimson" => Color::rgb(220, 20, 60),
        "hotpink" => Color::rgb(255, 105, 180),
        "skyblue" => Color::rgb(135, 206, 235),
        "khaki" => Color::rgb(240, 230, 140),
        "salmon" => Color::rgb(250, 128, 114),
        "coral" => Color::rgb(255, 127, 80),
        "violet" => Color::rgb(238, 130, 238),
        "indigo" => Color::rgb(75, 0, 130),
        "darkgreen" => Color::rgb(0, 100, 0),
        "darkred" => Color::rgb(139, 0, 0),
        "limegreen" => Color::rgb(50, 205, 50),
        "chartreuse" => Color::rgb(127, 255, 0),
        "dimgray" | "dimgrey" => Color::rgb(105, 105, 105),
        "darkgray" | "darkgrey" => Color::rgb(169, 169, 169),
        "lightgray" | "lightgrey" => Color::rgb(211, 211, 211),
        "whitesmoke" => Color::rgb(245, 245, 245),
        "ivory" => Color::rgb(255, 255, 240),
        "wheat" => Color::rgb(245, 222, 179),
        "sienna" => Color::rgb(160, 82, 45),
        "chocolate" => Color::rgb(210, 105, 30),
        "peru" => Color::rgb(205, 133, 63),
        "firebrick" => Color::rgb(178, 34, 34),
        "tomato" => Color::rgb(255, 99, 71),
        "orangered" => Color::rgb(255, 69, 0),
        "royalblue" => Color::rgb(65, 105, 225),
        "steelblue" => Color::rgb(70, 130, 180),
        "slategray" | "slategrey" => Color::rgb(112, 128, 144),
        "seagreen" => Color::rgb(46, 139, 87),
        "forestgreen" => Color::rgb(34, 139, 34),
        _ => Color::black(),
    }
}

// ---------------------------------------------------------------- styles
#[derive(Clone, Debug)]
pub enum Style {
    C(Color),
    Lin { x0: f32, y0: f32, x1: f32, y1: f32, stops: Vec<(f32, Color)> },
    Rad { x0: f32, y0: f32, r0: f32, x1: f32, y1: f32, r1: f32, stops: Vec<(f32, Color)> },
    Img { id: ImageId, x: f32, y: f32, w: f32, h: f32 },
}

impl Style {
    /// Canvas `addColorStop`
    pub fn stop<C: IntoColor>(mut self, o: f32, c: C) -> Self {
        let c = c.into_color();
        match &mut self {
            Style::Lin { stops, .. } | Style::Rad { stops, .. } => stops.push((o.clamp(0.0, 1.0), c)),
            _ => {}
        }
        self
    }
    pub fn add_stop<C: IntoColor>(&mut self, o: f32, c: C) {
        let c = c.into_color();
        if let Style::Lin { stops, .. } | Style::Rad { stops, .. } = self { stops.push((o.clamp(0.0, 1.0), c)) }
    }
}
pub fn lin(x0: f32, y0: f32, x1: f32, y1: f32) -> Style { Style::Lin { x0, y0, x1, y1, stops: vec![] } }
pub fn rad(x0: f32, y0: f32, r0: f32, x1: f32, y1: f32, r1: f32) -> Style { Style::Rad { x0, y0, r0, x1, y1, r1, stops: vec![] } }

pub trait IntoColor { fn into_color(self) -> Color; }
impl IntoColor for Color { fn into_color(self) -> Color { self } }
impl IntoColor for &str { fn into_color(self) -> Color { css(self) } }
impl IntoColor for String { fn into_color(self) -> Color { css(&self) } }
impl IntoColor for &String { fn into_color(self) -> Color { css(self) } }

pub trait IntoStyle { fn into_style(self) -> Style; }
impl IntoStyle for Style { fn into_style(self) -> Style { self } }
impl IntoStyle for &Style { fn into_style(self) -> Style { self.clone() } }
impl IntoStyle for Color { fn into_style(self) -> Style { Style::C(self) } }
impl IntoStyle for &str { fn into_style(self) -> Style { Style::C(css(self)) } }
impl IntoStyle for String { fn into_style(self) -> Style { Style::C(css(&self)) } }
impl IntoStyle for &String { fn into_style(self) -> Style { Style::C(css(self)) } }

// ---------------------------------------------------------------- composite
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Comp { Over, Lighter, DestIn, DestOut, SourceIn, Atop, Copy, Blend(BlendKind) }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BlendKind { Multiply, Screen, Overlay, SoftLight, HardLight, Difference, Hue, Saturation, Color, Luminosity, Darken, Lighten, ColorDodge }

fn comp_from(s: &str) -> Comp {
    match s {
        "lighter" => Comp::Lighter,
        "destination-in" => Comp::DestIn,
        "destination-out" => Comp::DestOut,
        "source-in" => Comp::SourceIn,
        "source-atop" => Comp::Atop,
        "copy" => Comp::Copy,
        "multiply" => Comp::Blend(BlendKind::Multiply),
        "screen" => Comp::Blend(BlendKind::Screen),
        "overlay" => Comp::Blend(BlendKind::Overlay),
        "soft-light" => Comp::Blend(BlendKind::SoftLight),
        "hard-light" => Comp::Blend(BlendKind::HardLight),
        "difference" => Comp::Blend(BlendKind::Difference),
        "hue" => Comp::Blend(BlendKind::Hue),
        "saturation" => Comp::Blend(BlendKind::Saturation),
        "color" => Comp::Blend(BlendKind::Color),
        "luminosity" => Comp::Blend(BlendKind::Luminosity),
        "darken" => Comp::Blend(BlendKind::Darken),
        "lighten" => Comp::Blend(BlendKind::Lighten),
        "color-dodge" => Comp::Blend(BlendKind::ColorDodge),
        _ => Comp::Over,
    }
}
fn blend_mode(b: BlendKind) -> BlendMode {
    match b {
        BlendKind::Multiply => BlendMode::Multiply,
        BlendKind::Screen => BlendMode::Screen,
        BlendKind::Overlay => BlendMode::Overlay,
        BlendKind::SoftLight => BlendMode::SoftLight,
        BlendKind::HardLight => BlendMode::HardLight,
        BlendKind::Difference => BlendMode::Difference,
        BlendKind::Hue => BlendMode::Hue,
        BlendKind::Saturation => BlendMode::Saturation,
        BlendKind::Color => BlendMode::Color,
        BlendKind::Luminosity => BlendMode::Luminosity,
        BlendKind::Darken => BlendMode::Darken,
        BlendKind::Lighten => BlendMode::Lighten,
        BlendKind::ColorDodge => BlendMode::ColorDodge,
    }
}

// ---------------------------------------------------------------- fonts
#[derive(Clone, Copy, Debug)]
pub struct Fonts {
    pub display: FontId,
    pub body: FontId,
    pub body_bold: FontId,
    pub body_italic: FontId,
    pub body_bold_italic: FontId,
    pub symbol: Option<FontId>,
    pub emoji: Option<FontId>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontSpec { pub size: f32, pub display: bool, pub bold: bool, pub italic: bool }

/// Gap between words in the display font, as a fraction of the font size.
const WORD_GAP: f32 = 0.36;

/// Parse a CSS font shorthand such as `italic 800 22px "Rubik", Arial`.
pub fn parse_font(s: &str) -> FontSpec {
    let mut f = FontSpec { size: 10.0, display: false, bold: false, italic: false };
    let lower = s.to_ascii_lowercase();
    for tok in lower.split_whitespace() {
        if let Some(px) = tok.strip_suffix("px") {
            if let Ok(v) = px.parse::<f32>() { f.size = v; }
        } else if tok == "bold" || tok == "bolder" { f.bold = true; }
        else if tok == "italic" || tok == "oblique" { f.italic = true; }
        else if let Ok(w) = tok.parse::<u32>() { if w >= 600 { f.bold = true; } }
    }
    f.display = lower.contains("bungee") || lower.contains("impact") || lower.contains("display");
    f
}

// ---------------------------------------------------------------- path
#[derive(Clone, Copy, Debug)]
enum Seg { M(f32, f32), L(f32, f32), Q(f32, f32, f32, f32), B(f32, f32, f32, f32, f32, f32), Z }

#[derive(Clone)]
struct St {
    fill: Style,
    stroke: Style,
    lw: f32,
    alpha: f32,
    comp: Comp,
    font: FontSpec,
    align: Align,
    baseline: Baseline,
    cap: LineCap,
    join: LineJoin,
    miter: f32,
    dash: Vec<f32>,
    dash_off: f32,
    shadow_blur: f32,
    shadow_color: Color,
    shadow_x: f32,
    shadow_y: f32,
    filter_blur: f32,
}
impl Default for St {
    fn default() -> Self {
        St {
            fill: Style::C(Color::black()),
            stroke: Style::C(Color::black()),
            lw: 1.0,
            alpha: 1.0,
            comp: Comp::Over,
            font: FontSpec { size: 10.0, display: false, bold: false, italic: false },
            align: Align::Left,
            baseline: Baseline::Alphabetic,
            cap: LineCap::Butt,
            join: LineJoin::Miter,
            miter: 10.0,
            dash: vec![],
            dash_off: 0.0,
            shadow_blur: 0.0,
            shadow_color: Color::rgbaf(0.0, 0.0, 0.0, 0.0),
            shadow_x: 0.0,
            shadow_y: 0.0,
            filter_blur: 0.0,
        }
    }
}

/// An off-screen canvas (the JS `document.createElement('canvas')`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Img { pub id: ImageId, pub w: u32, pub h: u32 }

pub struct Ctx {
    pub cv: Cv,
    pub fonts: Fonts,
    st: St,
    stack: Vec<St>,
    path: Vec<Seg>,
    cur: Option<(f32, f32)>,      // current point, user space at the time it was set
    start: Option<(f32, f32)>,    // sub-path start, user space
    base: Transform2D,            // letterbox transform for the screen target
    target_stack: Vec<(RenderTarget, Transform2D, Vec<St>, St)>,
    pub target: RenderTarget,
    pub w: f32,
    pub h: f32,
    pub blur_shadows: bool,
    frame: Option<Img>,
    snap: Option<Img>,
    trash: Vec<Img>,
    letter: (f32, f32, f32),
    /// Raw GL for the 3D garage (same context femtovg draws with).
    pub gl: Option<std::rc::Rc<glow::Context>>,
}

fn map(t: &Transform2D, x: f32, y: f32) -> (f32, f32) { t.transform_point(x, y) }

impl Ctx {
    pub fn new(cv: Cv, fonts: Fonts) -> Self {
        Ctx {
            cv, fonts, st: St::default(), stack: vec![], path: vec![], cur: None, start: None,
            base: Transform2D::identity(), target_stack: vec![], target: RenderTarget::Screen,
            w: 1280.0, h: 720.0, blur_shadows: true, frame: None, snap: None, trash: vec![], letter: (0.0, 0.0, 1.0), gl: None,
        }
    }

    /// Start a frame. The game is drawn into an off-screen frame image (logical 1280x720 scaled to
    /// the letterboxed window size) so screen effects can re-draw "the canvas so far" (`snapshot`).
    pub fn begin_frame(&mut self, win_w: u32, win_h: u32, logical_w: f32, logical_h: f32) {
        let (win_w, win_h) = (win_w.max(1), win_h.max(1));
        self.cv.set_size(win_w, win_h, 1.0);
        let s = (win_w as f32 / logical_w).min(win_h as f32 / logical_h);
        let fw = ((logical_w * s).round() as u32).max(1);
        let fh = ((logical_h * s).round() as u32).max(1);
        self.letter = (((win_w - fw.min(win_w)) / 2) as f32, ((win_h - fh.min(win_h)) / 2) as f32, s);
        if self.frame.map(|f| f.w != fw || f.h != fh).unwrap_or(true) {
            if let Some(f) = self.frame.take() { self.cv.delete_image(f.id); }
            if let Some(f) = self.snap.take() { self.cv.delete_image(f.id); }
            self.frame = Some(self.create_image(fw, fh));
            self.snap = Some(self.create_image(fw, fh));
        }
        let frame = self.frame.unwrap();
        self.base = Transform2D::scaling(s, s);
        self.w = logical_w;
        self.h = logical_h;
        self.stack.clear();
        self.target_stack.clear();
        self.st = St::default();
        self.cv.reset();
        self.target = RenderTarget::Image(frame.id);
        self.cv.set_render_target(self.target);
        self.cv.clear_rect(0, 0, fw, fh, Color::black());
        self.cv.reset_transform();
        self.cv.set_transform(&self.base);
        self.cv.scissor(0.0, 0.0, logical_w, logical_h);
        self.path.clear();
        self.cur = None;
    }

    /// Finish a frame: blit the frame image to the window, letterboxed, and flush.
    pub fn end_frame(&mut self) {
        while !self.target_stack.is_empty() { self.end_offscreen(); }
        let Some(frame) = self.frame else { return };
        self.cv.reset();
        self.target = RenderTarget::Screen;
        self.cv.set_render_target(RenderTarget::Screen);
        let (ww, wh) = (self.cv.width(), self.cv.height());
        self.cv.clear_rect(0, 0, ww, wh, Color::black());
        self.cv.reset_transform();
        let (ox, oy, _) = self.letter;
        let mut p = Path::new();
        p.rect(ox, oy, frame.w as f32, frame.h as f32);
        self.cv.fill_path(&p, &Paint::image(frame.id, ox, oy, frame.w as f32, frame.h as f32, 0.0, 1.0));
        self.cv.flush();
    }

    /// A copy of everything drawn so far this frame (the JS `ctx.canvas` used as an image source).
    /// Its size is in device pixels: use `img.w`/`img.h` as the source rect.
    pub fn snapshot(&mut self) -> Option<Img> {
        if !self.target_stack.is_empty() { return None; }
        let (frame, snap) = (self.frame?, self.snap?);
        self.cv.save();
        self.cv.set_render_target(RenderTarget::Image(snap.id));
        self.cv.reset_transform();
        self.cv.reset_scissor();
        self.cv.set_global_alpha(1.0);
        self.cv.global_composite_operation(CompositeOperation::Copy);
        let mut p = Path::new();
        p.rect(0.0, 0.0, snap.w as f32, snap.h as f32);
        self.cv.fill_path(&p, &Paint::image(frame.id, 0.0, 0.0, frame.w as f32, frame.h as f32, 0.0, 1.0));
        self.cv.set_render_target(RenderTarget::Image(frame.id));
        self.cv.restore();
        Some(snap)
    }

    /// Letterbox rectangle in window pixels (x, y, scale) — for mapping the mouse.
    pub fn letterbox(&self) -> (f32, f32, f32) { self.letter }

    // ------------------------------------------------ state
    pub fn save(&mut self) { self.stack.push(self.st.clone()); self.cv.save(); }
    pub fn restore(&mut self) {
        if let Some(s) = self.stack.pop() { self.st = s; self.cv.restore(); }
    }
    pub fn get_alpha(&self) -> f32 { self.st.alpha }
    /// `ctx.globalAlpha *= k`
    pub fn mul_alpha(&mut self, k: f32) { let a = self.st.alpha * k; self.global_alpha(a); }
    pub fn global_alpha(&mut self, a: f32) { self.st.alpha = if a.is_finite() { a.clamp(0.0, 1.0) } else { 1.0 }; self.cv.set_global_alpha(self.st.alpha); }
    pub fn comp(&mut self, s: &str) {
        self.st.comp = comp_from(s);
        let op = match self.st.comp {
            Comp::Lighter => CompositeOperation::Lighter,
            Comp::DestIn => CompositeOperation::DestinationIn,
            Comp::DestOut => CompositeOperation::DestinationOut,
            Comp::SourceIn => CompositeOperation::SourceIn,
            Comp::Atop => CompositeOperation::Atop,
            Comp::Copy => CompositeOperation::Copy,
            _ => CompositeOperation::SourceOver,
        };
        self.cv.global_composite_operation(op);
    }
    pub fn fill_style<S: IntoStyle>(&mut self, s: S) { self.st.fill = s.into_style(); }
    pub fn stroke_style<S: IntoStyle>(&mut self, s: S) { self.st.stroke = s.into_style(); }
    pub fn line_width(&mut self, w: f32) { if w.is_finite() && w > 0.0 { self.st.lw = w; } }
    pub fn get_line_width(&self) -> f32 { self.st.lw }
    pub fn line_cap(&mut self, s: &str) { self.st.cap = match s { "round" => LineCap::Round, "square" => LineCap::Square, _ => LineCap::Butt }; }
    pub fn line_join(&mut self, s: &str) { self.st.join = match s { "round" => LineJoin::Round, "bevel" => LineJoin::Bevel, _ => LineJoin::Miter }; }
    pub fn miter_limit(&mut self, m: f32) { self.st.miter = m; }
    pub fn set_line_dash(&mut self, d: &[f32]) { self.st.dash = d.to_vec(); }
    pub fn line_dash_offset(&mut self, o: f32) { self.st.dash_off = o; }
    pub fn font(&mut self, s: &str) { self.st.font = parse_font(s); }
    pub fn font_spec(&mut self, f: FontSpec) { self.st.font = f; }
    pub fn text_align(&mut self, s: &str) { self.st.align = match s { "center" => Align::Center, "right" | "end" => Align::Right, _ => Align::Left }; }
    pub fn text_baseline(&mut self, s: &str) {
        self.st.baseline = match s { "top" | "hanging" => Baseline::Top, "middle" => Baseline::Middle, "bottom" | "ideographic" => Baseline::Bottom, _ => Baseline::Alphabetic };
    }
    pub fn shadow_blur(&mut self, b: f32) { self.st.shadow_blur = b.max(0.0); }
    pub fn shadow_color<C: IntoColor>(&mut self, c: C) { self.st.shadow_color = c.into_color(); }
    pub fn shadow_offset(&mut self, x: f32, y: f32) { self.st.shadow_x = x; self.st.shadow_y = y; }
    /// `ctx.filter = 'blur(Npx)'` (the only filter the game uses); 0 clears it.
    pub fn filter_blur(&mut self, px: f32) { self.st.filter_blur = px.max(0.0); }

    // ------------------------------------------------ transform
    pub fn translate(&mut self, x: f32, y: f32) { if x.is_finite() && y.is_finite() { self.cv.translate(x, y); } }
    pub fn rotate(&mut self, a: f32) { if a.is_finite() { self.cv.rotate(a); } }
    pub fn scale(&mut self, x: f32, y: f32) { if x.is_finite() && y.is_finite() { self.cv.scale(x, y); } }
    pub fn transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) { self.cv.set_transform(&Transform2D::new(a, b, c, d, e, f)); }
    pub fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        self.cv.reset_transform();
        let base = self.base_for_target();
        self.cv.set_transform(&base);
        self.cv.set_transform(&Transform2D::new(a, b, c, d, e, f));
    }
    pub fn reset_transform(&mut self) { self.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0); }
    fn base_for_target(&self) -> Transform2D { if self.target_stack.is_empty() { self.base } else { Transform2D::identity() } }
    /// The current user->logical transform (the letterbox removed).
    pub fn get_transform(&self) -> Transform2D {
        let mut r = self.base_for_target().inverse();
        r.premultiply(&self.cv.transform());
        r
    }

    // ------------------------------------------------ path building (stored in device space)
    pub fn begin_path(&mut self) { self.path.clear(); self.cur = None; self.start = None; }
    fn dev(&self, x: f32, y: f32) -> (f32, f32) { map(&self.cv.transform(), x, y) }
    pub fn move_to(&mut self, x: f32, y: f32) {
        let (dx, dy) = self.dev(x, y);
        self.path.push(Seg::M(dx, dy));
        self.cur = Some((x, y));
        self.start = Some((x, y));
    }
    pub fn line_to(&mut self, x: f32, y: f32) {
        if self.cur.is_none() { return self.move_to(x, y); }
        let (dx, dy) = self.dev(x, y);
        self.path.push(Seg::L(dx, dy));
        self.cur = Some((x, y));
    }
    pub fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        if self.cur.is_none() { self.move_to(cx, cy); }
        let t = self.cv.transform();
        let (a, b) = map(&t, cx, cy);
        let (c, d) = map(&t, x, y);
        self.path.push(Seg::Q(a, b, c, d));
        self.cur = Some((x, y));
    }
    pub fn bezier_to(&mut self, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32) {
        if self.cur.is_none() { self.move_to(c1x, c1y); }
        let t = self.cv.transform();
        let (a, b) = map(&t, c1x, c1y);
        let (c, d) = map(&t, c2x, c2y);
        let (e, f) = map(&t, x, y);
        self.path.push(Seg::B(a, b, c, d, e, f));
        self.cur = Some((x, y));
    }
    pub fn close_path(&mut self) {
        if self.cur.is_some() {
            self.path.push(Seg::Z);
            self.cur = self.start;
        }
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.move_to(x, y);
        self.line_to(x + w, y);
        self.line_to(x + w, y + h);
        self.line_to(x, y + h);
        self.close_path();
        self.move_to(x, y);
    }
    pub fn round_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let r = r.min(w.abs() / 2.0).min(h.abs() / 2.0).max(0.0);
        self.move_to(x + r, y);
        self.arc_to(x + w, y, x + w, y + h, r);
        self.arc_to(x + w, y + h, x, y + h, r);
        self.arc_to(x, y + h, x, y, r);
        self.arc_to(x, y, x + w, y, r);
        self.close_path();
    }
    /// Canvas `ellipse()` (and `arc()` when rx == ry, rot == 0).
    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, a0: f32, a1: f32, ccw: bool) {
        if !(cx.is_finite() && cy.is_finite() && rx.is_finite() && ry.is_finite() && a0.is_finite() && a1.is_finite()) { return; }
        let rx = rx.abs();
        let ry = ry.abs();
        let mut sweep = a1 - a0;
        if !ccw {
            if sweep >= TAU { sweep = TAU; } else { sweep = sweep.rem_euclid(TAU); }
        } else if -sweep >= TAU { sweep = -TAU; } else { sweep = -((-sweep).rem_euclid(TAU)); }
        let (cr, sr) = (rot.cos(), rot.sin());
        let pt = |a: f32| {
            let (x, y) = (rx * a.cos(), ry * a.sin());
            (cx + x * cr - y * sr, cy + x * sr + y * cr)
        };
        let (sx, sy) = pt(a0);
        if self.cur.is_some() { self.line_to(sx, sy); } else { self.move_to(sx, sy); }
        let n = ((sweep.abs() / (PI / 2.0)).ceil() as usize).max(1);
        let da = sweep / n as f32;
        let k = 4.0 / 3.0 * (da / 4.0).tan();
        let t = self.cv.transform();
        let mut a = a0;
        for _ in 0..n {
            let b = a + da;
            let (ca, sa, cb, sb) = (a.cos(), a.sin(), b.cos(), b.sin());
            let p1 = (rx * (ca - k * sa), ry * (sa + k * ca));
            let p2 = (rx * (cb + k * sb), ry * (sb - k * cb));
            let p3 = (rx * cb, ry * sb);
            let tr = |p: (f32, f32)| (cx + p.0 * cr - p.1 * sr, cy + p.0 * sr + p.1 * cr);
            let (q1, q2, q3) = (tr(p1), tr(p2), tr(p3));
            let (a1x, a1y) = map(&t, q1.0, q1.1);
            let (a2x, a2y) = map(&t, q2.0, q2.1);
            let (a3x, a3y) = map(&t, q3.0, q3.1);
            self.path.push(Seg::B(a1x, a1y, a2x, a2y, a3x, a3y));
            a = b;
        }
        self.cur = Some(pt(a0 + sweep));
    }
    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) { self.ellipse(cx, cy, r, r, 0.0, a0, a1, false); }
    pub fn arc_ccw(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, ccw: bool) { self.ellipse(cx, cy, r, r, 0.0, a0, a1, ccw); }
    /// Full circle helper (`arc(x, y, r, 0, TAU)`).
    pub fn circle(&mut self, cx: f32, cy: f32, r: f32) { self.ellipse(cx, cy, r, r, 0.0, 0.0, TAU, false); }
    pub fn arc_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, r: f32) {
        let Some((x0, y0)) = self.cur else { return self.move_to(x1, y1) };
        let (v1x, v1y) = (x0 - x1, y0 - y1);
        let (v2x, v2y) = (x2 - x1, y2 - y1);
        let l1 = (v1x * v1x + v1y * v1y).sqrt();
        let l2 = (v2x * v2x + v2y * v2y).sqrt();
        if l1 < 1e-6 || l2 < 1e-6 || r <= 1e-6 { return self.line_to(x1, y1); }
        let cross = v1x * v2y - v1y * v2x;
        if cross.abs() < 1e-6 { return self.line_to(x1, y1); }
        let cosang = ((v1x * v2x + v1y * v2y) / (l1 * l2)).clamp(-1.0, 1.0);
        let ang = cosang.acos();
        let d = r / (ang / 2.0).tan();
        let (u1x, u1y) = (v1x / l1, v1y / l1);
        let (u2x, u2y) = (v2x / l2, v2y / l2);
        let (t1x, t1y) = (x1 + u1x * d, y1 + u1y * d);
        let (t2x, t2y) = (x1 + u2x * d, y1 + u2y * d);
        // centre: along bisector
        let (bx, by) = (u1x + u2x, u1y + u2y);
        let bl = (bx * bx + by * by).sqrt().max(1e-6);
        let dc = r / (ang / 2.0).sin();
        let (cx, cy) = (x1 + bx / bl * dc, y1 + by / bl * dc);
        let a0 = (t1y - cy).atan2(t1x - cx);
        let a1 = (t2y - cy).atan2(t2x - cx);
        let ccw = cross > 0.0;
        self.line_to(t1x, t1y);
        self.ellipse(cx, cy, r, r, 0.0, a0, a1, ccw);
    }

    fn build_path(&self) -> Option<Path> {
        if self.path.is_empty() { return None; }
        let inv = self.cv.transform().inverse();
        if !inv.0.iter().all(|v| v.is_finite()) { return None; }
        let mut p = Path::new();
        let m = |x: f32, y: f32| map(&inv, x, y);
        for s in &self.path {
            match *s {
                Seg::M(x, y) => { let (a, b) = m(x, y); p.move_to(a, b); }
                Seg::L(x, y) => { let (a, b) = m(x, y); p.line_to(a, b); }
                Seg::Q(cx, cy, x, y) => { let (a, b) = m(cx, cy); let (c, d) = m(x, y); p.quad_to(a, b, c, d); }
                Seg::B(a1, b1, a2, b2, x, y) => {
                    let (c1, d1) = m(a1, b1); let (c2, d2) = m(a2, b2); let (e, f) = m(x, y);
                    p.bezier_to(c1, d1, c2, d2, e, f);
                }
                Seg::Z => p.close(),
            }
        }
        Some(p)
    }

    // ------------------------------------------------ paint
    fn paint_of(&self, s: &Style) -> Paint {
        let mut p = match s {
            Style::C(c) => Paint::color(*c),
            Style::Lin { x0, y0, x1, y1, stops } => {
                if stops.is_empty() { Paint::color(Color::rgbaf(0.0, 0.0, 0.0, 0.0)) } else { Paint::linear_gradient_stops(*x0, *y0, *x1, *y1, stops.iter().copied()) }
            }
            Style::Rad { x0, y0, r0, x1, y1, r1, stops } => {
                if stops.is_empty() { Paint::color(Color::rgbaf(0.0, 0.0, 0.0, 0.0)) } else { Paint::two_point_radial_gradient_stops(*x0, *y0, *r0, *x1, *y1, *r1, stops.iter().copied()) }
            }
            Style::Img { id, x, y, w, h } => Paint::image(*id, *x, *y, *w, *h, 0.0, 1.0),
        };
        p.set_anti_alias(true);
        p
    }
    fn stroke_paint(&self, s: &Style) -> Paint {
        let mut p = self.paint_of(s);
        p.set_line_width(self.st.lw);
        p.set_line_cap(self.st.cap);
        p.set_line_join(self.st.join);
        p.set_miter_limit(self.st.miter);
        if !self.st.dash.is_empty() {
            p.set_line_dash(&self.st.dash);
            p.set_line_dash_offset(self.st.dash_off);
        }
        p
    }
    fn text_paint(&self, s: &Style, text: &str) -> Paint {
        let mut p = self.paint_of(s);
        let f = self.st.font;
        let main = if f.display { self.fonts.display } else {
            match (f.bold, f.italic) {
                (true, true) => self.fonts.body_bold_italic,
                (true, false) => self.fonts.body_bold,
                (false, true) => self.fonts.body_italic,
                _ => self.fonts.body,
            }
        };
        let mut list = vec![main];
        #[cfg(target_arch = "wasm32")] // the browser build's own arrows are clearer than Bungee's: look there first
        if f.display && text.contains(['←', '→', '↑', '↓']) { if let Some(s) = self.fonts.symbol { list.insert(0, s); } }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = text;
        if let Some(s) = self.fonts.symbol { list.push(s); }
        if let Some(e) = self.fonts.emoji { list.push(e); }
        p.set_font(&list);
        p.set_font_size(f.size.max(1.0));
        p.set_text_align(self.st.align);
        p.set_text_baseline(self.st.baseline);
        p
    }
    fn shadow_on(&self) -> bool { self.st.shadow_blur > 0.5 && self.st.shadow_color.a > 0.004 }

    /// Run a draw op with the current composite mode and shadow.
    fn op<F: FnMut(&mut Cv, bool)>(&mut self, mut f: F) {
        let blend = if let Comp::Blend(b) = self.st.comp { Some(blend_mode(b)) } else { None };
        let fb = self.st.filter_blur;
        let mut opened = 0;
        if let Some(b) = blend { if self.cv.begin_layer(&LayerEffects::new().with_blend(b)) { opened += 1; } }
        if fb > 0.3 && self.blur_shadows {
            if self.cv.begin_layer(&LayerEffects::new().with_filters(&[ImageFilter::GaussianBlur { sigma_x: fb, sigma_y: fb }])) { opened += 1; }
        }
        if self.shadow_on() {
            let sb = self.st.shadow_blur;
            if self.blur_shadows {
                let ok = self.cv.begin_layer(&LayerEffects::new().with_filters(&[ImageFilter::GaussianBlur { sigma_x: sb * 0.5, sigma_y: sb * 0.5 }]));
                self.cv.save();
                let (sx, sy) = (self.st.shadow_x, self.st.shadow_y);
                if sx != 0.0 || sy != 0.0 {
                    let mut t = Transform2D::translation(sx, sy);
                    t.premultiply(&self.cv.transform());
                    self.cv.reset_transform();
                    self.cv.set_transform(&t);
                }
                f(&mut self.cv, true);
                self.cv.restore();
                if ok { self.cv.end_layer(); }
            } else {
                f(&mut self.cv, true);
            }
        }
        f(&mut self.cv, false);
        for _ in 0..opened { self.cv.end_layer(); }
    }

    pub fn fill(&mut self) { self.fill_rule(false) }
    pub fn fill_evenodd(&mut self) { self.fill_rule(true) }
    fn fill_rule(&mut self, evenodd: bool) {
        let Some(path) = self.build_path() else { return };
        let mut p = self.paint_of(&self.st.fill);
        p.set_fill_rule(if evenodd { FillRule::EvenOdd } else { FillRule::NonZero });
        let sc = self.st.shadow_color;
        let mut sp = Paint::color(sc);
        sp.set_fill_rule(p.fill_rule());
        self.op(|cv, shadow| cv.fill_path(&path, if shadow { &sp } else { &p }));
    }
    pub fn stroke(&mut self) {
        let Some(path) = self.build_path() else { return };
        let p = self.stroke_paint(&self.st.stroke);
        let sp = self.stroke_paint(&Style::C(self.st.shadow_color));
        self.op(|cv, shadow| cv.stroke_path(&path, if shadow { &sp } else { &p }));
    }
    pub fn clip(&mut self) {
        if let Some(path) = self.build_path() { self.cv.clip_path(&path, FillRule::NonZero); }
        else { self.cv.clip_path(&Path::new(), FillRule::NonZero); }
    }
    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        if !(x.is_finite() && y.is_finite() && w.is_finite() && h.is_finite()) { return; }
        let mut path = Path::new();
        path.rect(x, y, w, h);
        let p = self.paint_of(&self.st.fill);
        let sp = Paint::color(self.st.shadow_color);
        self.op(|cv, shadow| cv.fill_path(&path, if shadow { &sp } else { &p }));
    }
    pub fn stroke_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let mut path = Path::new();
        path.rect(x, y, w, h);
        let p = self.stroke_paint(&self.st.stroke);
        let sp = self.stroke_paint(&Style::C(self.st.shadow_color));
        self.op(|cv, shadow| cv.stroke_path(&path, if shadow { &sp } else { &p }));
    }
    pub fn clear_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.cv.save();
        self.cv.global_composite_operation(CompositeOperation::Copy);
        self.cv.set_global_alpha(1.0);
        let mut path = Path::new();
        path.rect(x, y, w, h);
        self.cv.fill_path(&path, &Paint::color(Color::rgbaf(0.0, 0.0, 0.0, 0.0)));
        self.cv.restore();
    }

    // ------------------------------------------------ text
    /// The display font's own space is so narrow that words run together ("RUNG 1OF 20"), so display text is
    /// laid out word by word with a wider gap. Returns (x offset, word) pairs and the total width.
    fn word_runs(&self, text: &str) -> (Vec<(f32, String)>, f32) {
        let gap = self.st.font.size * WORD_GAP;
        let (mut out, mut x) = (vec![], 0.0);
        for (i, w) in text.split(' ').enumerate() {
            if i > 0 { x += gap; }
            if w.is_empty() { continue; }
            out.push((x, w.to_string()));
            x += self.raw_measure(w);
        }
        (out, x)
    }
    fn text_op(&mut self, text: &str, x: f32, y: f32, mut p: Paint, mut sp: Paint, stroke: bool) {
        let runs = if self.st.font.display && text.contains(' ') {
            let (mut r, total) = self.word_runs(text);
            let off = match self.st.align { Align::Center => -total / 2.0, Align::Right => -total, _ => 0.0 };
            for q in r.iter_mut() { q.0 += off; }
            p.set_text_align(Align::Left); sp.set_text_align(Align::Left);
            r
        } else { vec![(0.0, text.to_string())] };
        self.op(|cv, shadow| for (dx, w) in &runs {
            let q = if shadow { &sp } else { &p };
            let _ = if stroke { cv.stroke_text(x + dx, y, w, q) } else { cv.fill_text(x + dx, y, w, q) };
        });
    }
    pub fn fill_text(&mut self, text: &str, x: f32, y: f32) {
        if text.is_empty() || !x.is_finite() || !y.is_finite() { return; }
        let p = self.text_paint(&self.st.fill, text);
        let mut sp = self.text_paint(&Style::C(self.st.shadow_color), text);
        sp.set_color(self.st.shadow_color);
        self.text_op(text, x, y, p, sp, false);
    }
    pub fn stroke_text(&mut self, text: &str, x: f32, y: f32) {
        if text.is_empty() || !x.is_finite() || !y.is_finite() { return; }
        let mut p = self.text_paint(&self.st.stroke, text);
        p.set_line_width(self.st.lw);
        p.set_line_join(self.st.join);
        p.set_line_cap(self.st.cap);
        let mut sp = self.text_paint(&Style::C(self.st.shadow_color), text);
        sp.set_line_width(self.st.lw);
        self.text_op(text, x, y, p, sp, true);
    }
    /// Neon-tube lettering, centred on (x, y), drawn into the current off-screen image `on` (scaled by `ss`).
    /// The font builds letters from overlapping pieces, so simply stroking them shows every seam (the bars inside
    /// H, F and E). Here the strokes are drawn first and the solid letter is cut out, leaving one clean outline.
    pub fn neon_text(&mut self, on: Img, ss: f32, text: &str, x: f32, y: f32, size: f32, col: &str, tube: f32, glows: &[f32]) {
        let mut ring = |outer: f32, inner: f32, col: &str| -> Img {
            let i = self.create_image(on.w, on.h);
            self.begin_offscreen(i, true);
            self.scale(ss, ss);
            self.font_spec(FontSpec { size, display: true, bold: false, italic: false });
            self.text_align("center"); self.text_baseline("middle"); self.line_join("round");
            self.stroke_style(col); self.line_width(outer * 2.0); self.stroke_text(text, x, y);
            self.comp("destination-out");
            self.fill_style("#000"); self.fill_text(text, x, y);
            if inner > 0.0 { self.stroke_style("#000"); self.line_width(inner * 2.0); self.stroke_text(text, x, y); }
            self.end_offscreen();
            i
        };
        let glass = ring(tube, 0.0, col);
        let core = ring(tube * 0.7, tube * 0.3, "rgba(255,255,255,0.9)");
        let (w, h) = (on.w as f32 / ss, on.h as f32 / ss);
        for g in glows { self.filter_blur(g * 0.5 * ss); self.draw_image_wh(glass, 0.0, 0.0, w, h); }
        self.filter_blur(0.0);
        self.draw_image_wh(glass, 0.0, 0.0, w, h);
        self.draw_image_wh(core, 0.0, 0.0, w, h);
        self.delete_later(glass); self.delete_later(core);
    }
    /// Device pixels per logical pixel on screen; cached text sprites are drawn at this size so they stay sharp.
    pub fn px_scale(&self) -> f32 { self.base.average_scale().clamp(0.5, 4.0) }
    /// `fillText(text, x, y, maxWidth)`: squeezes the text horizontally to fit.
    pub fn fill_text_max(&mut self, text: &str, x: f32, y: f32, max_w: f32) {
        let w = self.measure(text);
        if w <= max_w || w <= 0.0 { return self.fill_text(text, x, y); }
        self.save();
        self.translate(x, y);
        self.scale(max_w / w, 1.0);
        self.fill_text(text, 0.0, 0.0);
        self.restore();
    }
    pub fn stroke_text_max(&mut self, text: &str, x: f32, y: f32, max_w: f32) {
        let w = self.measure(text);
        if w <= max_w || w <= 0.0 { return self.stroke_text(text, x, y); }
        self.save();
        self.translate(x, y);
        self.scale(max_w / w, 1.0);
        self.stroke_text(text, 0.0, 0.0);
        self.restore();
    }
    /// `measureText(text).width` in user units.
    pub fn measure(&self, text: &str) -> f32 {
        if self.st.font.display && text.contains(' ') { self.word_runs(text).1 } else { self.raw_measure(text) }
    }
    fn raw_measure(&self, text: &str) -> f32 {
        if text.is_empty() { return 0.0; }
        let mut p = self.text_paint(&Style::C(Color::black()), text);
        p.set_text_align(Align::Left);
        // femtovg already answers in user units whatever the window scale is; dividing by the scale again made every
        // width too small in any window bigger than 1280x720 (late wrapping, text running out of its box)
        match self.cv.measure_text(0.0, 0.0, text, &p) { Ok(m) => m.width(), Err(_) => text.chars().count() as f32 * self.st.font.size * 0.55 }
    }

    // ------------------------------------------------ images / off-screen canvases
    pub fn create_image(&mut self, w: u32, h: u32) -> Img {
        let id = self.cv.create_image_empty(w.max(1) as usize, h.max(1) as usize, PixelFormat::Rgba8, ImageFlags::FLIP_Y | ImageFlags::PREMULTIPLIED).expect("image");
        Img { id, w: w.max(1), h: h.max(1) }
    }
    pub fn create_image_nearest(&mut self, w: u32, h: u32) -> Img {
        let id = self.cv.create_image_empty(w.max(1) as usize, h.max(1) as usize, PixelFormat::Rgba8, ImageFlags::FLIP_Y | ImageFlags::PREMULTIPLIED | ImageFlags::NEAREST).expect("image");
        Img { id, w: w.max(1), h: h.max(1) }
    }
    pub fn delete_image(&mut self, img: Img) { self.cv.delete_image(img.id); }
    /// Delete an image this frame may already have drawn: it goes once the queued drawing has been flushed.
    pub fn delete_later(&mut self, img: Img) { self.trash.push(img); }
    /// Redirect drawing into an off-screen image; `end_offscreen` returns to the previous target.
    pub fn begin_offscreen(&mut self, img: Img, clear: bool) {
        let saved = (self.target, self.cv.transform(), std::mem::take(&mut self.stack), self.st.clone());
        self.target_stack.push(saved);
        self.cv.save();
        self.target = RenderTarget::Image(img.id);
        self.cv.set_render_target(self.target);
        self.cv.reset_transform();
        self.cv.reset_scissor();
        self.cv.set_global_alpha(1.0);
        self.cv.global_composite_operation(CompositeOperation::SourceOver);
        self.st = St::default();
        if clear { self.cv.clear_rect(0, 0, img.w, img.h, Color::rgbaf(0.0, 0.0, 0.0, 0.0)); }
        self.path.clear();
        self.cur = None;
    }
    pub fn end_offscreen(&mut self) {
        while !self.stack.is_empty() { self.restore(); }
        if let Some((t, _tr, stack, st)) = self.target_stack.pop() {
            self.cv.restore();
            self.target = t;
            self.cv.set_render_target(t);
            self.stack = stack;
            self.st = st;
        }
        self.path.clear();
        self.cur = None;
    }
    pub fn clear_image(&mut self, img: Img) { self.cv.clear_rect(0, 0, img.w, img.h, Color::rgbaf(0.0, 0.0, 0.0, 0.0)); }
    /// `drawImage(img, x, y)`
    pub fn draw_image(&mut self, img: Img, x: f32, y: f32) { self.draw_image_wh(img, x, y, img.w as f32, img.h as f32) }
    /// `drawImage(img, x, y, w, h)`
    pub fn draw_image_wh(&mut self, img: Img, x: f32, y: f32, w: f32, h: f32) {
        self.draw_image_sub(img, 0.0, 0.0, img.w as f32, img.h as f32, x, y, w, h)
    }
    /// `drawImage(img, sx, sy, sw, sh, dx, dy, dw, dh)`
    pub fn draw_image_sub(&mut self, img: Img, sx: f32, sy: f32, sw: f32, sh: f32, dx: f32, dy: f32, dw: f32, dh: f32) {
        if sw <= 0.0 || sh <= 0.0 || dw == 0.0 || dh == 0.0 || !dx.is_finite() || !dy.is_finite() { return; }
        let kx = dw / sw;
        let ky = dh / sh;
        let mut path = Path::new();
        path.rect(dx, dy, dw, dh);
        let p = Paint::image(img.id, dx - sx * kx, dy - sy * ky, img.w as f32 * kx, img.h as f32 * ky, 0.0, 1.0);
        let sp = Paint::color(self.st.shadow_color);
        self.op(|cv, shadow| cv.fill_path(&path, if shadow { &sp } else { &p }));
    }

    pub fn flush(&mut self) { self.cv.flush(); for i in std::mem::take(&mut self.trash) { self.cv.delete_image(i.id); } }

    // ------------------------------------------------ raw GL interop (the 3D garage)
    /// Size of the frame image in device pixels.
    pub fn frame_px(&self) -> (u32, u32) { self.frame.map(|f| (f.w, f.h)).unwrap_or((1280, 720)) }
    /// After raw GL calls: make femtovg re-bind its current framebuffer at the next flush.
    pub fn rebind_target(&mut self) {
        let t = self.target;
        self.cv.set_render_target(RenderTarget::Screen);
        self.cv.set_render_target(t);
    }
    /// The GL texture behind an image (draw into it with this Ctx, then sample it from raw GL).
    pub fn native_tex(&self, img: Img) -> Option<glow::Texture> {
        let t = self.cv.get_native_texture(img.id).ok()?;
        #[cfg(target_arch = "wasm32")] // femtovg hands out the browser's own texture object; give it a handle in our context
        let t = unsafe { self.gl.as_ref()?.register_external_texture(t) };
        Some(t)
    }
    /// Show a texture rendered with raw GL through the canvas (stored bottom-up, like femtovg's own targets).
    pub fn wrap_native(&mut self, tex: glow::Texture, w: u32, h: u32) -> Option<Img> { self.wrap_as(tex, w, h, ImageFlags::FLIP_Y) }
    /// The same for a see-through picture whose colours are already multiplied by their alpha.
    pub fn wrap_native_premul(&mut self, tex: glow::Texture, w: u32, h: u32) -> Option<Img> { self.wrap_as(tex, w, h, ImageFlags::FLIP_Y | ImageFlags::PREMULTIPLIED) }
    /// The picture being drawn this frame.
    pub fn frame_img(&self) -> Option<Img> { self.frame }
    fn wrap_as(&mut self, tex: glow::Texture, w: u32, h: u32, flags: ImageFlags) -> Option<Img> {
        let info = femtovg::ImageInfo::new(flags, w as usize, h as usize, PixelFormat::Rgba8);
        #[cfg(target_arch = "wasm32")]
        let tex = self.gl.as_ref()?.as_web_gl_texture(tex)?;
        self.cv.create_image_from_native_texture(tex, info).ok().map(|id| Img { id, w, h })
    }
}

// ---------------------------------------------------------------- small math helpers shared everywhere
thread_local! { static SEED: std::cell::Cell<u64> = const { std::cell::Cell::new(0x9E37_79B9_7F4A_7C15) }; }
pub fn seed_rng(s: u64) { SEED.with(|c| c.set(s | 1)); }
/// Swap the whole generator state (the LAN simulation keeps its own stream, so drawing never disturbs it).
pub fn swap_rng(s: u64) -> u64 { SEED.with(|c| c.replace(if s == 0 { 1 } else { s })) }
pub fn rng_now() -> u64 { SEED.with(|c| c.get()) }
/// `Math.random()`
pub fn rnd() -> f32 {
    SEED.with(|c| {
        let mut x = c.get();
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        c.set(x);
        ((x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32) / (1u64 << 24) as f32
    })
}
pub fn rndr(a: f32, b: f32) -> f32 { a + (b - a) * rnd() }
pub fn clamp(v: f32, a: f32, b: f32) -> f32 { if v < a { a } else if v > b { b } else { v } }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn sign(v: f32) -> f32 { if v > 0.0 { 1.0 } else if v < 0.0 { -1.0 } else { 0.0 } }
/// JS `x | 0` for positive and negative numbers.
pub fn trunc(v: f32) -> i32 { v as i32 }
pub fn hsla(h: f32, s: f32, l: f32, a: f32) -> Color {
    let (r, g, b) = hsl_to_rgb(h, s / 100.0, l / 100.0);
    Color::rgbaf(r, g, b, a.clamp(0.0, 1.0))
}
pub fn hsl(h: f32, s: f32, l: f32) -> Color { hsla(h, s, l, 1.0) }
/// Same colour with a new alpha.
pub fn with_alpha(c: Color, a: f32) -> Color { Color::rgbaf(c.r, c.g, c.b, a.clamp(0.0, 1.0)) }
