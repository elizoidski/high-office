// HIGH OFFICE — THE GARAGE: what you have done in here. High scores, the to-do list on the whiteboard, the trophies in
// the cabinet and the golden lighters, kept between visits.
use crate::gfx::Ctx;
use crate::plat;

/// The to-do list: short name on the board, and what to do.
pub const GOALS: [(&str, &str); 15] = [
    ("POOL SHARK", "clear the pool table"), ("BULLSEYE", "hit the red in the middle"), ("ON FIRE", "sink 5 hoops in a row"), ("HEAVYWEIGHT", "2000 points on the punching bag"),
    ("MOTORCADE", "score 3000 in Motorcade"), ("ORDER, ORDER", "clear a board of Gavel Break"), ("RESIDENT DJ", "make a beat and let it play"), ("DONUTS", "spin the car right round"),
    ("CAN CRUSHER", "knock over every can"), ("GOOD DOG", "play fetch 5 times"), ("GOLDEN BROWN", "toast a perfect marshmallow"), ("GRAND FINALE", "light 10 fireworks"),
    ("STARGAZER", "spot 5 things in the sky"), ("LIGHTER THIEF", "find all 10 golden lighters"), ("HOST", "throw a party with 5 guests"),
];
/// Numbers worth keeping: name in the file, and whether a lower one is better.
const KEYS: [(&str, bool); 8] = [("pool", true), ("darts", false), ("hoops", false), ("bag", false), ("road", false), ("bricks", false), ("cans", true), ("fetch", false)];

#[derive(Clone, Default)]
pub struct Book { pub best: [f32; 8], pub done: u32, pub lighters: u32, pub sights: u32, pub beat: String, pub fresh: Vec<usize>, dirty: bool, wait: f32 }
impl Book {
    pub fn load() -> Book {
        let mut b = Book::default(); if crate::game::test_mode() { return b; }
        if let Some(t) = plat::load("garage_log.txt") { for l in t.lines() { if let Some((k, v)) = l.split_once('=') { let (k, v) = (k.trim(), v.trim()); match k {
            "done" => b.done = v.parse().unwrap_or(0), "lighters" => b.lighters = v.parse().unwrap_or(0), "sights" => b.sights = v.parse().unwrap_or(0), "beat" => b.beat = v.to_string(),
            _ => if let Some(i) = KEYS.iter().position(|q| q.0 == k) { b.best[i] = v.parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(0.0).max(0.0); }
        } } } }
        b
    }
    fn save(&self) {
        if crate::game::test_mode() { return; }
        let mut s = format!("done={}\nlighters={}\nsights={}\nbeat={}\n", self.done, self.lighters, self.sights, self.beat); for (i, k) in KEYS.iter().enumerate() { s += &format!("{}={}\n", k.0, self.best[i]); }
        plat::store("garage_log.txt", &s);
    }
    /// Save a moment after the last change.
    pub fn tick(&mut self, dt: f32) { if self.dirty { self.wait -= dt; if self.wait <= 0.0 { self.dirty = false; self.save(); } } }
    pub fn flush(&mut self) { if std::mem::take(&mut self.dirty) { self.save(); } }
    pub fn touch(&mut self) { self.dirty = true; self.wait = 1.0; }
    pub fn best(&self, k: &str) -> f32 { KEYS.iter().position(|q| q.0 == k).map(|i| self.best[i]).unwrap_or(0.0) }
    /// Hand in a score; true when it is a new record.
    pub fn score(&mut self, k: &str, v: f32) -> bool {
        let Some(i) = KEYS.iter().position(|q| q.0 == k) else { return false }; let b = self.best[i];
        if v > 0.0 && (b <= 0.0 || if KEYS[i].1 { v < b } else { v > b }) { self.best[i] = v; self.touch(); true } else { false }
    }
    pub fn has(&self, i: usize) -> bool { self.done >> i & 1 == 1 }
    pub fn count(&self) -> u32 { self.done.count_ones() }
    /// Tick something off the list (by its name on the board).
    pub fn win(&mut self, name: &str) { if let Some(i) = GOALS.iter().position(|g| g.0 == name) { if !self.has(i) { self.done |= 1 << i; self.fresh.push(i); self.touch(); } } }

    /// The whiteboard by the pool table.
    pub fn draw_board(&self, c: &mut Ctx, w: f32, h: f32) {
        c.fill_style("#f3f5f4"); c.fill_rect(0.0, 0.0, w, h); c.fill_style("rgba(60,90,140,0.05)"); for i in 0..5 { c.begin_path(); c.ellipse(90.0 + i as f32 * 120.0, 60.0 + (i * 83 % 300) as f32, 120.0, 26.0, -0.4, 0.0, std::f32::consts::TAU, false); c.fill(); }
        c.text_baseline("alphabetic"); c.text_align("left"); c.fill_style("#1f3557"); c.font("34px Bungee"); c.fill_text("HOUSE TO-DO LIST", 22.0, 44.0);
        c.stroke_style("#c0392b"); c.line_width(4.0); c.begin_path(); c.move_to(22.0, 56.0); c.quad_to(200.0, 49.0, 388.0, 57.0); c.stroke();
        c.text_align("right"); c.fill_style("#1f8a4a"); c.font("30px Bungee"); c.fill_text(&format!("{}/{}", self.count(), GOALS.len()), w - 22.0, 44.0); c.text_align("left");
        for (i, (name, what)) in GOALS.iter().enumerate() {
            let (x, y) = (22.0 + (i / 8) as f32 * 302.0, 92.0 + (i % 8) as f32 * 44.0); let on = self.has(i);
            c.stroke_style("#1f3557"); c.line_width(2.5); c.stroke_rect(x, y - 15.0, 18.0, 18.0);
            if on { c.stroke_style("#1f8a4a"); c.line_width(5.0); c.begin_path(); c.move_to(x + 2.0, y - 8.0); c.line_to(x + 8.0, y); c.line_to(x + 24.0, y - 22.0); c.stroke(); }
            c.fill_style(if on { "#1f8a4a" } else { "#1c1f26" }); c.font("16px Bungee"); c.fill_text(name, x + 30.0, y - 3.0); c.fill_style("#5a6270"); c.font("15px Arial"); c.fill_text(what, x + 30.0, y + 15.0);
        }
        c.fill_style("#c0392b"); c.font("bold 15px Arial"); c.fill_text("whoever ate my yogurt: I KNOW", 324.0, 420.0);
    }
}
