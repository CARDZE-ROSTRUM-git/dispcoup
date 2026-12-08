//! DispCoup — пиксельное окно в стиле AMI BIOS для поворота экрана 90/180/270.
//!
//! Запускается из панели KDE (плазмоид org.neko.dispcoup) или из меню.
//! Поворот: kscreen-doctor (KDE), xrandr (X11), wlr-randr (wlroots).

use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, FontId, Id, Pos2, Rect, Sense, Stroke, Vec2};

const W: f32 = 820.0;
const H: f32 = 620.0;
const FONT: &[u8] = include_bytes!("../assets/PressStart2P-Regular.ttf");

const COLORS: [(&str, &str); 9] = [
    ("white", "#e9e9e9"),
    ("gray", "#9aa3b2"),
    ("red", "#ff4d4d"),
    ("orange", "#ff9a3c"),
    ("yellow", "#f2e04d"),
    ("green", "#54ff9f"),
    ("cyan", "#4de1ff"),
    ("blue", "#5b8cff"),
    ("violet", "#b06bff"),
];
const PINK: (&str, &str) = ("pink", "#ff5fa2");

// ----------------------------------------------------------------------------- утилиты

fn hex(s: &str) -> Color32 {
    let s = s.trim_start_matches('#');
    let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).unwrap_or(0);
    Color32::from_rgb(p(0), p(2), p(4))
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

fn scale(c: Color32, k: f32) -> Color32 {
    let f = |x: u8| (x as f32 * k).clamp(0.0, 255.0) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

/// насыщенный оттенок акцента, но заданной яркости — для фона в стиле BIOS
fn tint(c: Color32, v: f32) -> Color32 {
    let r = c.r() as f32 / 255.0;
    let g = c.g() as f32 / 255.0;
    let b = c.b() as f32 / 255.0;
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    let d = mx - mn;
    if d < 0.02 {
        // серый/белый — классический синий BIOS
        return Color32::from_rgb(0, 0, (255.0 * v) as u8);
    }
    let h = if mx == r {
        60.0 * (((g - b) / d) % 6.0)
    } else if mx == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let s = if mx == 0.0 { 0.0 } else { d / mx };
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;
    let (r2, g2, b2) = match ((h % 360.0 + 360.0) % 360.0 / 60.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Color32::from_rgb(
        ((r2 + m) * 255.0) as u8,
        ((g2 + m) * 255.0) as u8,
        ((b2 + m) * 255.0) as u8,
    )
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into()))
}

fn config_path() -> PathBuf {
    home().join(".config/dispcoup/config.ini")
}

fn cache_dir() -> PathBuf {
    home().join(".cache/dispcoup")
}

#[derive(Clone)]
struct Config {
    theme: String,
    color: String,
    auto_close: bool,
    scale: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self { theme: "light".into(), color: "cyan".into(), auto_close: true, scale: 1.0 }
    }
}

impl Config {
    fn load() -> Self {
        let mut cfg = Self::default();
        if let Ok(text) = std::fs::read_to_string(config_path()) {
            for line in text.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    let v = v.trim().to_string();
                    match k.trim() {
                        "theme" => cfg.theme = v,
                        "color" => cfg.color = v,
                        "auto_close" => cfg.auto_close = v == "true" || v == "1",
                        "scale" => cfg.scale = v.parse().unwrap_or(cfg.scale),
                        _ => {}
                    }
                }
            }
        }
        cfg
    }

    fn save(&self) {
        let path = config_path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(
            path,
            format!(
                "theme={}\ncolor={}\nauto_close={}\nscale={}\n",
                self.theme, self.color, self.auto_close, self.scale
            ),
        );
    }
}

// ----------------------------------------------------------------------------- палитра (BIOS)

#[derive(Clone)]
struct Palette {
    accent: Color32,
    accent_dark: Color32,
    on_accent: Color32,
    bg_top: Color32,
    bg_mid: Color32,
    bg_bot: Color32,
    panel: Color32,
    panel_text: Color32,
    panel_bold: Color32,
    border: Color32,
    sel_bg: Color32,
    sel_fg: Color32,
    tile: Color32,
    tile_text: Color32,
    hi: Color32,
    lo: Color32,
    help: Color32,
    err: Color32,
}

fn accent_pair(key: &str) -> (&'static str, &'static str) {
    if key == PINK.0 {
        return (PINK.1, "#ffffff");
    }
    for (k, v) in COLORS {
        if k == key {
            let c = hex(v);
            let lum = (0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32) / 255.0;
            return (v, if lum > 0.55 { "#000000" } else { "#ffffff" });
        }
    }
    (COLORS[6].1, "#000000")
}

impl Palette {
    fn new(cfg: &Config) -> Self {
        let dark = cfg.theme != "light";
        let (acc, on_acc) = accent_pair(&cfg.color);
        let accent = hex(acc);
        let bg_mid = tint(accent, if dark { 0.20 } else { 0.62 });
        let bg_top = scale(bg_mid, 0.10);
        let bg_bot = scale(bg_mid, 0.06);
        if dark {
            Self {
                accent,
                accent_dark: lerp(accent, Color32::BLACK, 0.55),
                on_accent: hex(on_acc),
                bg_top,
                bg_mid,
                bg_bot,
                panel: hex("#0c0c14"),
                panel_text: hex("#c9d2e8"),
                panel_bold: hex("#ffffff"),
                border: accent,
                sel_bg: accent,
                sel_fg: hex("#000000"),
                tile: hex("#181824"),
                tile_text: hex("#dbe2f5"),
                hi: hex("#3a3a4c"),
                lo: hex("#000000"),
                help: hex("#8f9ab5"),
                err: hex("#ff5a5a"),
            }
        } else {
            Self {
                accent,
                accent_dark: lerp(accent, Color32::BLACK, 0.5),
                on_accent: hex(on_acc),
                bg_top,
                bg_mid,
                bg_bot,
                panel: hex("#c6c6c6"),
                panel_text: hex("#000088"),
                panel_bold: hex("#000060"),
                border: hex("#000060"),
                sel_bg: hex("#000000"),
                sel_fg: hex("#ffffff"),
                tile: hex("#d6d6d6"),
                tile_text: hex("#000088"),
                hi: hex("#ffffff"),
                lo: hex("#8c8c8c"),
                help: hex("#0000a8"),
                err: hex("#a00000"),
            }
        }
    }
}

// ----------------------------------------------------------------------------- поворот экрана

#[derive(Clone, Default)]
struct ScreenState {
    backend: String,
    outputs: Vec<String>,
    rotation: Option<i32>,
    error: String,
}

fn run(cmd: &[&str]) -> Option<(bool, String, String)> {
    let out = Command::new(cmd[0]).args(&cmd[1..]).output().ok()?;
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

fn which(bin: &str) -> bool {
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|p| p.join(bin).is_file()))
        .unwrap_or(false)
}

fn kscreen_state() -> Option<ScreenState> {
    let (ok, out, _) = run(&["kscreen-doctor", "-j"])?;
    if !ok || !out.trim_start().starts_with('{') {
        return None;
    }
    let json: serde_json::Value = serde_json::from_str(&out).ok()?;
    let outs = json.get("outputs")?.as_array()?;
    let mut names = Vec::new();
    let mut rotation = 0i32;
    let mut first = true;
    for o in outs {
        let enabled = o.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
        let connected = o.get("connected").and_then(|v| v.as_bool()).unwrap_or(true);
        if !(enabled && connected) {
            continue;
        }
        if let Some(n) = o.get("name").and_then(|v| v.as_str()) {
            names.push(n.to_string());
        }
        if first {
            let rot = o.get("rotation").and_then(|v| v.as_i64()).unwrap_or(1);
            rotation = match rot {
                8 => 90,
                4 => 180,
                2 => 270,
                _ => 0,
            };
            first = false;
        }
    }
    Some(ScreenState {
        backend: "kscreen-doctor".into(),
        outputs: names,
        rotation: Some(rotation),
        error: String::new(),
    })
}

fn xrandr_state() -> Option<ScreenState> {
    let (ok, out, _) = run(&["xrandr", "--query"])?;
    if !ok || !out.contains("connected") {
        return None;
    }
    let mut names = Vec::new();
    let mut rotation = 0;
    for line in out.lines() {
        if line.contains(" connected") {
            let name = line.split_whitespace().next().unwrap_or("").to_string();
            if !name.is_empty() {
                names.push(name);
            }
            for (tok, deg) in [("left", 270), ("right", 90), ("inverted", 180), ("normal", 0)] {
                if line.contains(&format!(" {tok} (")) {
                    rotation = deg;
                    break;
                }
            }
        }
    }
    Some(ScreenState {
        backend: "xrandr".into(),
        outputs: names,
        rotation: Some(rotation),
        error: String::new(),
    })
}

fn wlr_state() -> Option<ScreenState> {
    let (ok, out, _) = run(&["wlr-randr"])?;
    if !ok || out.trim().is_empty() {
        return None;
    }
    let mut names = Vec::new();
    let mut rotation = 0;
    let mut single = true;
    for line in out.lines() {
        if !line.starts_with(' ') && !line.trim().is_empty() {
            names.push(line.split_whitespace().next().unwrap_or("").to_string());
            if names.len() > 1 {
                single = false;
            }
        }
        if line.contains("Transform:") && single {
            let v = line.split("Transform:").nth(1).unwrap_or("").trim();
            rotation = match v {
                "90" => 90,
                "180" => 180,
                "270" => 270,
                _ => 0,
            };
        }
    }
    Some(ScreenState {
        backend: "wlr-randr".into(),
        outputs: names,
        rotation: Some(rotation),
        error: String::new(),
    })
}

fn screen_state() -> ScreenState {
    if which("kscreen-doctor") {
        if let Some(s) = kscreen_state() {
            if !s.outputs.is_empty() {
                return s;
            }
        }
    }
    if std::env::var_os("DISPLAY").is_some() {
        if let Some(s) = xrandr_state() {
            if !s.outputs.is_empty() {
                return s;
            }
        }
    }
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        if let Some(s) = wlr_state() {
            if !s.outputs.is_empty() {
                return s;
            }
        }
    }
    ScreenState {
        backend: "none".into(),
        outputs: Vec::new(),
        rotation: None,
        error: "NO DISPLAY BACKEND FOUND".into(),
    }
}

fn apply_rotation(deg: i32, st: &ScreenState) -> Result<(), String> {
    if st.outputs.is_empty() {
        return Err("NO ACTIVE OUTPUT".into());
    }
    let ok = match st.backend.as_str() {
        "kscreen-doctor" => {
            let name = match deg {
                90 => "right",
                180 => "inverted",
                270 => "left",
                _ => "normal",
            };
            let mut args = vec!["kscreen-doctor".to_string()];
            for o in &st.outputs {
                args.push(format!("output.{o}.rotation.{name}"));
            }
            let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
            run(&refs)
        }
        "xrandr" => {
            let name = match deg {
                90 => "right",
                180 => "inverted",
                270 => "left",
                _ => "normal",
            };
            let mut args = vec!["xrandr".to_string()];
            for o in &st.outputs {
                args.push("--output".into());
                args.push(o.clone());
                args.push("--rotate".into());
                args.push(name.into());
            }
            let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
            run(&refs)
        }
        "wlr-randr" => {
            let name = match deg {
                90 => "90",
                180 => "180",
                270 => "270",
                _ => "normal",
            };
            let mut args = vec!["wlr-randr".to_string()];
            for o in &st.outputs {
                args.push("--output".into());
                args.push(o.clone());
                args.push("--transform".into());
                args.push(name.into());
            }
            let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
            run(&refs)
        }
        _ => return Err("NO DISPLAY BACKEND FOUND".into()),
    };
    match ok {
        Some((true, _, _)) => Ok(()),
        Some((false, out, err)) => {
            let msg = if !err.trim().is_empty() { err } else { out };
            Err(msg
                .lines()
                .last()
                .unwrap_or("COMMAND FAILED")
                .trim()
                .chars()
                .take(60)
                .collect())
        }
        None => Err("FAILED TO START COMMAND".into()),
    }
}

// ----------------------------------------------------------------------------- рисование

struct Draw {
    p: egui::Painter,
    pal: Palette,
}

impl Draw {
    fn bevel(&self, r: Rect, raised: bool, w: f32) {
        let (hi, lo) = if raised {
            (self.pal.hi, self.pal.lo)
        } else {
            (self.pal.lo, self.pal.hi)
        };
        for i in 0..w as i32 {
            let f = i as f32;
            let rr = Rect::from_min_max(
                Pos2::new(r.left() + f, r.top() + f),
                Pos2::new(r.right() - f, r.bottom() - f),
            );
            self.p.rect_filled(
                Rect::from_min_max(rr.left_top(), Pos2::new(rr.right(), rr.top() + 1.0)),
                0.0,
                hi,
            );
            self.p.rect_filled(
                Rect::from_min_max(rr.left_top(), Pos2::new(rr.left() + 1.0, rr.bottom())),
                0.0,
                hi,
            );
            self.p.rect_filled(
                Rect::from_min_max(Pos2::new(rr.left(), rr.bottom() - 1.0), rr.right_bottom()),
                0.0,
                lo,
            );
            self.p.rect_filled(
                Rect::from_min_max(Pos2::new(rr.right() - 1.0, rr.top()), rr.right_bottom()),
                0.0,
                lo,
            );
        }
    }

    fn text(&self, pos: Pos2, align: Align2, s: &str, size: f32, color: Color32) {
        self.p.text(pos, align, s, FontId::proportional(size), color);
    }

    fn gradient_v(&self, r: Rect, top: Color32, bottom: Color32, rows: f32) {
        let n = rows as i32;
        for i in 0..n {
            let t = i as f32 / (n.max(1) as f32 - 1.0).max(1.0);
            let y = r.top() + r.height() * (i as f32 / n as f32);
            let h = r.height() / n as f32;
            self.p.rect_filled(
                Rect::from_min_size(Pos2::new(r.left(), y), Vec2::new(r.width(), h + 1.0)),
                0.0,
                lerp(top, bottom, t),
            );
        }
    }

    /// большая плитка-кнопка; (hover, clicked)
    fn tile(&self, ui: &mut egui::Ui, r: Rect, id: &str, active: bool) -> (bool, bool) {
        let resp = ui.interact(r, Id::new(id), Sense::click());
        let hover = resp.hovered();
        if hover {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let down = resp.is_pointer_button_down_on();
        let bg = if active || down { self.pal.sel_bg } else { self.pal.tile };
        self.p.rect_filled(r, 0.0, bg);
        self.bevel(r, !down && !active, 3.0);
        if active || hover {
            self.p.rect_stroke(
                r.shrink(4.0),
                0.0,
                Stroke::new(2.0, self.pal.accent),
                egui::StrokeKind::Inside,
            );
        }
        (hover, resp.clicked())
    }

    fn text_tile(&self, r: Rect, small: &str, big: &str, fg: Color32, sub: Color32) {
        self.text(
            Pos2::new(r.center().x, r.top() + 16.0),
            Align2::CENTER_TOP,
            big,
            26.0,
            fg,
        );
        self.text(
            Pos2::new(r.center().x, r.bottom() - 26.0),
            Align2::CENTER_TOP,
            small,
            9.0,
            sub,
        );
    }
}

// ----------------------------------------------------------------------------- приложение

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Display,
    Appearance,
}

struct App {
    cfg: Config,
    pal: Palette,
    page: Page,
    state: ScreenState,
    status: String,
    status_err: bool,
    scan_t: f32,
    placed: bool,
    show_flag: Arc<AtomicBool>,
    ctx_slot: Arc<std::sync::Mutex<Option<egui::Context>>>,
    ctx_ready: bool,
    last_refresh: Instant,
    last_rot: i32,
    angle_f: f32,
    animating: bool,
    anim_from: f32,
    anim_to: f32,
    anim_t: f32,
    close_at: Option<Instant>,
    state_slot: Arc<std::sync::Mutex<Option<ScreenState>>>,
    refresh_pending: bool,
    pending_resize: Option<f32>,
    _lock: Option<std::fs::File>,
}

impl App {
    fn new(
        cc: &eframe::CreationContext<'_>,
        show_flag: Arc<AtomicBool>,
        ctx_slot: Arc<std::sync::Mutex<Option<egui::Context>>>,
    ) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "pixel".to_owned(),
            Arc::new(egui::FontData::from_static(FONT)),
        );
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap()
            .insert(0, "pixel".to_owned());
        cc.egui_ctx.set_fonts(fonts);
        cc.egui_ctx.set_visuals(egui::Visuals::dark());

        let cfg = Config::load();
        cc.egui_ctx.set_zoom_factor(cfg.scale.clamp(0.6, 1.4));
        let pal = Palette::new(&cfg);
        let state = ScreenState::default();
        let rot = 0;
        Self {
            status: "STARTING...".into(),
            status_err: false,
            cfg,
            pal,
            page: if std::env::var("PIXEL_ROTATE_PAGE").as_deref() == Ok("appearance") {
                Page::Appearance
            } else {
                Page::Display
            },
            state,
            scan_t: 0.0,
            placed: false,
            show_flag,
            ctx_slot,
            ctx_ready: false,
            last_refresh: Instant::now(),
            last_rot: rot,
            angle_f: rot as f32,
            animating: false,
            anim_from: rot as f32,
            anim_to: rot as f32,
            anim_t: 1.0,
            close_at: None,
            state_slot: Arc::new(std::sync::Mutex::new(None)),
            refresh_pending: false,
            pending_resize: None,
            _lock: None,
        }
    }

    fn set_theme(&mut self, theme: &str) {
        self.cfg.theme = theme.into();
        self.cfg.save();
        self.pal = Palette::new(&self.cfg);
    }

    fn set_color(&mut self, color: &str) {
        self.cfg.color = color.into();
        self.cfg.save();
        self.pal = Palette::new(&self.cfg);
    }

    fn set_status(&mut self, text: &str, err: bool) {
        self.status = text.into();
        self.status_err = err;
    }

    fn rotate(&mut self, deg: i32) {
        if self.state.outputs.is_empty() {
            self.state = screen_state();
        }
        let from = self.angle_f;
        let delta = ((deg as f32 - from + 540.0) % 360.0) - 180.0;
        self.anim_from = from;
        self.anim_to = from + delta;
        self.anim_t = 0.0;
        self.animating = true;
        self.set_status(&format!("APPLYING {deg} DEG ..."), false);
        match apply_rotation(deg, &self.state) {
            Ok(()) => {
                std::thread::sleep(Duration::from_millis(300));
                self.state = screen_state();
                self.last_rot = self.state.rotation.unwrap_or(0);
                self.set_status(&format!("OK. ROTATION SET TO {deg} DEG"), false);
                if self.cfg.auto_close {
                    self.close_at = Some(Instant::now() + Duration::from_millis(220));
                }
            }
            Err(e) => self.set_status(&format!("ERROR: {e}"), true),
        }
    }

    fn fit_scale(&self, monitor: Option<Vec2>) -> f32 {
        let mut z = self.cfg.scale.clamp(0.6, 1.4);
        if let Some(size) = monitor {
            let zx = (size.x * 0.96) / W;
            let zy = (size.y * 0.92) / H;
            z = z.min(zx.min(zy)).max(0.4);
        }
        z
    }

    fn apply_scale(&mut self, ctx: &egui::Context) {
        let z = self.fit_scale(ctx.input(|i| i.viewport().monitor_size));
        ctx.set_zoom_factor(z);
        // размер запросим на следующем кадре, когда egui применит zoom
        self.pending_resize = Some(z);
    }

    fn cycle_color(&mut self, dir: i32) {
        let mut list: Vec<&str> = COLORS.iter().map(|c| c.0).collect();
        list.push(PINK.0);
        let idx = list.iter().position(|k| *k == self.cfg.color).unwrap_or(0);
        let n = list.len() as i32;
        let next = ((idx as i32 + dir).rem_euclid(n)) as usize;
        let key = list[next].to_string();
        self.set_color(&key);
    }

    // ------------------------------------------------------------------ страницы

    fn draw_display(&mut self, ui: &mut egui::Ui, d: &Draw, area: Rect) {
        let x = area.left();
        let width = area.width();
        let mut y = area.top();

        d.text(
            Pos2::new(x, y),
            Align2::LEFT_TOP,
            "Display Rotation",
            15.0,
            self.pal.panel_bold,
        );
        y += 30.0;
        d.p.line_segment(
            [Pos2::new(x, y), Pos2::new(area.right(), y)],
            Stroke::new(2.0, self.pal.panel_text),
        );
        y += 12.0;

        let rot = self.state.rotation.unwrap_or(0);
        let out = if self.state.outputs.is_empty() {
            "NONE".to_string()
        } else {
            self.state.outputs.join(", ").to_uppercase()
        };
        d.text(
            Pos2::new(x, y),
            Align2::LEFT_TOP,
            &format!("OUTPUT: {out}    MODE: {rot} DEG"),
            10.0,
            self.pal.panel_text,
        );
        y += 30.0;

        // плитки 2x2
        let gap = 14.0;
        let tw = (width - gap) / 2.0;
        let th = 122.0;
        let modes = [
            (90, "CLOCKWISE", "TURN RIGHT"),
            (180, "UPSIDE DOWN", "FLIP 180"),
            (270, "COUNTER-CLOCK", "TURN LEFT"),
            (0, "NORMAL", "RESET"),
        ];
        for (i, (deg, name, hint)) in modes.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(x + (i % 2) as f32 * (tw + gap), y + (i / 2) as f32 * (th + gap)),
                Vec2::new(tw, th),
            );
            let active = rot == *deg;
            let (hover, clicked) = d.tile(ui, r, &format!("rot{deg}"), active);
            let fg = if active {
                self.pal.sel_fg
            } else if hover {
                self.pal.accent
            } else {
                self.pal.tile_text
            };
            let sub = if active || hover {
                fg
            } else {
                self.pal.help
            };
            d.text(
                Pos2::new(r.center().x, r.top() + 18.0),
                Align2::CENTER_TOP,
                &format!("{deg}\u{00b0}"),
                34.0,
                fg,
            );
            d.text(
                Pos2::new(r.center().x, r.top() + 66.0),
                Align2::CENTER_TOP,
                name,
                11.0,
                fg,
            );
            d.text(
                Pos2::new(r.center().x, r.top() + 90.0),
                Align2::CENTER_TOP,
                hint,
                8.0,
                sub,
            );
            if clicked {
                self.rotate(*deg);
            }
        }
        y += th * 2.0 + gap + 18.0;

        // нижний ряд
        let bw = 240.0;
        let bh = 52.0;
        let l = Rect::from_min_size(Pos2::new(x, y), Vec2::new(bw, bh));
        let (h, clicked) = d.tile(ui, l, "settings", false);
        d.text(
            l.center(),
            Align2::CENTER_CENTER,
            "SETTINGS",
            13.0,
            if h { self.pal.accent } else { self.pal.tile_text },
        );
        if clicked {
            self.page = Page::Appearance;
        }
        let r = Rect::from_min_size(Pos2::new(area.right() - bw, y), Vec2::new(bw, bh));
        let (h, clicked) = d.tile(ui, r, "close", false);
        d.text(
            r.center(),
            Align2::CENTER_CENTER,
            "CLOSE",
            13.0,
            if h { self.pal.accent } else { self.pal.tile_text },
        );
        if clicked {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn draw_appearance(&mut self, ui: &mut egui::Ui, d: &Draw, area: Rect) {
        let x = area.left();
        let mut y = area.top();

        d.text(
            Pos2::new(x, y),
            Align2::LEFT_TOP,
            "Appearance Setup",
            15.0,
            self.pal.panel_bold,
        );
        y += 30.0;
        d.p.line_segment(
            [Pos2::new(x, y), Pos2::new(area.right(), y)],
            Stroke::new(2.0, self.pal.panel_text),
        );
        y += 14.0;

        d.text(
            Pos2::new(x, y),
            Align2::LEFT_TOP,
            "THEME",
            10.0,
            self.pal.panel_text,
        );
        y += 20.0;
        let tw = 200.0;
        let th = 50.0;
        for (i, (key, label)) in [("light", "LIGHT"), ("dark", "DARK")].iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(x + i as f32 * (tw + 12.0), y),
                Vec2::new(tw, th),
            );
            let active = (self.cfg.theme == "light") == (key == &"light");
            let (h, clicked) = d.tile(ui, r, &format!("theme{key}"), active);
            d.text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                13.0,
                if active {
                    self.pal.sel_fg
                } else if h {
                    self.pal.accent
                } else {
                    self.pal.tile_text
                },
            );
            if clicked {
                self.set_theme(key);
            }
        }
        y += th + 16.0;

        d.text(
            Pos2::new(x, y),
            Align2::LEFT_TOP,
            "ACCENT",
            10.0,
            self.pal.panel_text,
        );
        y += 20.0;
        let sw = 66.0;
        let sh = 40.0;
        let gap = 10.0;
        let list: Vec<(&str, &str)> = COLORS
            .iter()
            .copied()
            .chain(std::iter::once(PINK))
            .collect();
        for (i, (key, value)) in list.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(x + (i % 5) as f32 * (sw + gap), y + (i / 5) as f32 * (sh + gap)),
                Vec2::new(sw, sh),
            );
            let resp = ui.interact(r, Id::new(("sw", key)), Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            d.p.rect_filled(r, 0.0, hex(value));
            d.bevel(r, true, 3.0);
            if self.cfg.color == *key {
                d.p.rect_stroke(
                    r.shrink(5.0),
                    0.0,
                    Stroke::new(3.0, self.pal.sel_bg),
                    egui::StrokeKind::Inside,
                );
            }
            if resp.clicked() {
                self.set_color(key);
            }
        }
        y += sh * 2.0 + gap + 16.0;

        // переключатель автозакрытия
        let tr = Rect::from_min_size(Pos2::new(x, y), Vec2::new(420.0, 54.0));
        let resp = ui.interact(tr, Id::new("autoclose"), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        d.text(
            Pos2::new(tr.left() + 4.0, tr.center().y),
            Align2::LEFT_CENTER,
            "CLOSE AFTER ROTATE",
            10.0,
            self.pal.panel_bold,
        );
        let sw = Rect::from_min_size(
            Pos2::new(tr.right() - 128.0, tr.center().y - 18.0),
            Vec2::new(124.0, 36.0),
        );
        d.p.rect_filled(sw, 0.0, self.pal.lo);
        d.bevel(sw, false, 2.0);
        let on = self.cfg.auto_close;
        let knob = Rect::from_min_size(
            Pos2::new(
                if on { sw.right() - 60.0 } else { sw.left() + 4.0 },
                sw.top() + 4.0,
            ),
            Vec2::new(56.0, 28.0),
        );
        d.p.rect_filled(knob, 0.0, if on { self.pal.accent } else { self.pal.tile });
        d.bevel(knob, true, 2.0);
        d.text(
            knob.center(),
            Align2::CENTER_CENTER,
            if on { "ON" } else { "OFF" },
            8.0,
            if on { self.pal.on_accent } else { self.pal.tile_text },
        );
        if resp.clicked() {
            self.cfg.auto_close = !self.cfg.auto_close;
            self.cfg.save();
        }

        // размер окна
        let sz_x = area.right() - 310.0;
        d.text(
            Pos2::new(sz_x, tr.center().y),
            Align2::LEFT_CENTER,
            "SIZE",
            10.0,
            self.pal.panel_bold,
        );
        let minus = Rect::from_min_size(
            Pos2::new(sz_x + 62.0, tr.center().y - 27.0),
            Vec2::new(54.0, 54.0),
        );
        let (h, clicked) = d.tile(ui, minus, "sizeminus", false);
        d.text(
            minus.center(),
            Align2::CENTER_CENTER,
            "-",
            18.0,
            if h { self.pal.accent } else { self.pal.tile_text },
        );
        if clicked {
            self.cfg.scale = (self.cfg.scale - 0.1).clamp(0.6, 1.4);
            self.cfg.save();
            self.apply_scale(ui.ctx());
        }
        d.text(
            Pos2::new(sz_x + 168.0, tr.center().y),
            Align2::CENTER_CENTER,
            &format!("{}%", (self.cfg.scale * 100.0).round() as i32),
            11.0,
            self.pal.panel_text,
        );
        let plus = Rect::from_min_size(
            Pos2::new(sz_x + 226.0, tr.center().y - 27.0),
            Vec2::new(54.0, 54.0),
        );
        let (h, clicked) = d.tile(ui, plus, "sizeplus", false);
        d.text(
            plus.center(),
            Align2::CENTER_CENTER,
            "+",
            18.0,
            if h { self.pal.accent } else { self.pal.tile_text },
        );
        if clicked {
            self.cfg.scale = (self.cfg.scale + 0.1).clamp(0.6, 1.4);
            self.cfg.save();
            self.apply_scale(ui.ctx());
        }

        y += 54.0 + 16.0;

        let bw = 240.0;
        let bh = 52.0;
        let l = Rect::from_min_size(Pos2::new(x, y), Vec2::new(bw, bh));
        let (h, clicked) = d.tile(ui, l, "back", false);
        d.text(
            l.center(),
            Align2::CENTER_CENTER,
            "BACK",
            13.0,
            if h { self.pal.accent } else { self.pal.tile_text },
        );
        if clicked {
            self.page = Page::Display;
        }
        let r = Rect::from_min_size(Pos2::new(area.right() - bw, y), Vec2::new(bw, bh));
        let (h, clicked) = d.tile(ui, r, "close", false);
        d.text(
            r.center(),
            Align2::CENTER_CENTER,
            "CLOSE",
            13.0,
            if h { self.pal.accent } else { self.pal.tile_text },
        );
        if clicked {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn draw_ui(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(Color32::BLACK).inner_margin(0.0))
            .show(ctx, |ui| {
                let p = ui.painter().clone();
                let d = Draw { p: p.clone(), pal: self.pal.clone() };
                let full = Rect::from_min_size(Pos2::ZERO, Vec2::new(W, H));

                // фон: градиент в тон акцента, как у AMI BIOS
                d.gradient_v(
                    Rect::from_min_max(full.left_top(), Pos2::new(W, H * 0.5)),
                    self.pal.bg_top,
                    self.pal.bg_mid,
                    24.0,
                );
                d.gradient_v(
                    Rect::from_min_max(Pos2::new(0.0, H * 0.5), Pos2::new(W, H)),
                    self.pal.bg_mid,
                    self.pal.bg_bot,
                    24.0,
                );
                let mut yy = 0.0;
                while yy < H {
                    p.line_segment(
                        [Pos2::new(0.0, yy), Pos2::new(W, yy)],
                        Stroke::new(1.0, Color32::from_black_alpha(60)),
                    );
                    yy += 3.0;
                }

                // бегущая полоса CRT
                {
                    let pos = (self.scan_t * 55.0) % (H + 80.0) - 80.0;
                    let band = Rect::from_min_size(Pos2::new(0.0, pos), Vec2::new(W, 40.0));
                    p.rect_filled(
                        band,
                        0.0,
                        Color32::from_rgba_unmultiplied(
                            self.pal.accent.r(),
                            self.pal.accent.g(),
                            self.pal.accent.b(),
                            9,
                        ),
                    );
                    p.line_segment(
                        [Pos2::new(0.0, pos + 20.0), Pos2::new(W, pos + 20.0)],
                        Stroke::new(
                            2.0,
                            Color32::from_rgba_unmultiplied(
                                self.pal.accent.r(),
                                self.pal.accent.g(),
                                self.pal.accent.b(),
                                28,
                            ),
                        ),
                    );
                }

                // верхняя полоса
                let band = Rect::from_min_size(Pos2::new(0.0, 8.0), Vec2::new(W, 44.0));
                p.rect_filled(band, 0.0, self.pal.accent);
                p.line_segment(
                    [Pos2::new(0.0, band.bottom()), Pos2::new(W, band.bottom())],
                    Stroke::new(2.0, self.pal.hi),
                );
                d.text(
                    band.center(),
                    Align2::CENTER_CENTER,
                    "BIOS SETUP UTILITY",
                    16.0,
                    self.pal.on_accent,
                );

                // вкладки
                let tab_y = 54.0;
                let tw = 170.0;
                let tx = W / 2.0 - tw;
                for (i, (label, page)) in [
                    ("DISPLAY", Page::Display),
                    ("APPEARANCE", Page::Appearance),
                ]
                .iter()
                .enumerate()
                {
                    let r = Rect::from_min_size(
                        Pos2::new(tx + i as f32 * tw, tab_y),
                        Vec2::new(tw, 32.0),
                    );
                    let resp = ui.interact(r, Id::new(("tab", i)), Sense::click());
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let active = self.page == *page;
                    let fg = if active || resp.hovered() {
                        self.pal.hi
                    } else {
                        Color32::from_gray(150)
                    };
                    d.text(r.center(), Align2::CENTER_CENTER, label, 11.0, fg);
                    if active {
                        p.rect_filled(
                            Rect::from_min_size(
                                Pos2::new(r.left() + 4.0, r.bottom() - 4.0),
                                Vec2::new(r.width() - 8.0, 4.0),
                            ),
                            0.0,
                            self.pal.panel,
                        );
                    }
                    if resp.clicked() {
                        self.page = *page;
                    }
                }

                // основная панель
                let body = Rect::from_min_max(Pos2::new(14.0, 92.0), Pos2::new(W - 14.0, 532.0));
                p.rect_filled(body, 0.0, self.pal.panel);
                d.bevel(body, false, 2.0);
                p.rect_stroke(
                    body.shrink(2.0),
                    0.0,
                    Stroke::new(1.0, self.pal.border),
                    egui::StrokeKind::Inside,
                );
                let inner = Rect::from_min_max(
                    Pos2::new(body.left() + 22.0, body.top() + 18.0),
                    Pos2::new(body.right() - 22.0, body.bottom() - 10.0),
                );
                match self.page {
                    Page::Display => self.draw_display(ui, &d, inner),
                    Page::Appearance => self.draw_appearance(ui, &d, inner),
                }

                // нижняя строка
                let footer = Rect::from_min_size(Pos2::new(0.0, 546.0), Vec2::new(W, 48.0));
                p.rect_filled(footer, 0.0, self.pal.accent_dark);
                p.line_segment(
                    [Pos2::new(0.0, footer.top()), Pos2::new(W, footer.top())],
                    Stroke::new(2.0, self.pal.hi),
                );
                let status_color = if self.status_err { self.pal.err } else { self.pal.hi };
                let via = self.state.backend.to_uppercase();
                d.text(
                    Pos2::new(14.0, footer.center().y),
                    Align2::LEFT_CENTER,
                    &format!("v1.0  {}   VIA {}", self.status, via),
                    9.0,
                    status_color,
                );
                let keys = match self.page {
                    Page::Display => "1-4 QUICK ROTATE     F2 SETUP     ESC EXIT",
                    Page::Appearance => "LEFT/RIGHT CHANGE     F2 DISPLAY     ESC EXIT",
                };
                d.text(
                    Pos2::new(W - 14.0, footer.center().y),
                    Align2::RIGHT_CENTER,
                    keys,
                    9.0,
                    self.pal.hi,
                );

                // крестик закрытия в титуле (отдельно от зоны перетаскивания)
                let xr = Rect::from_min_size(
                    Pos2::new(W - 58.0, band.top() + 6.0),
                    Vec2::new(50.0, 32.0),
                );
                let resp = ui.interact(xr, Id::new("titleclose"), Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    p.rect_filled(xr, 0.0, Color32::from_black_alpha(70));
                }
                let stroke = Stroke::new(3.0, self.pal.on_accent);
                let pad = 15.0;
                p.line_segment(
                    [
                        Pos2::new(xr.left() + pad, xr.top() + 9.0),
                        Pos2::new(xr.right() - pad, xr.bottom() - 9.0),
                    ],
                    stroke,
                );
                p.line_segment(
                    [
                        Pos2::new(xr.right() - pad, xr.top() + 9.0),
                        Pos2::new(xr.left() + pad, xr.bottom() - 9.0),
                    ],
                    stroke,
                );
                if resp.clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                let drag_zone = Rect::from_min_max(
                    band.left_top(),
                    Pos2::new(xr.left() - 4.0, band.bottom()),
                );
                let drag = ui.interact(drag_zone, Id::new("drag"), Sense::drag());
                if drag.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if drag.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::Grab);
                }
            });
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.02, 1.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.ctx_ready {
            *self.ctx_slot.lock().unwrap() = Some(ctx.clone());
            self.ctx_ready = true;
        }

        if self.pending_resize.take().is_some() {
            // set_zoom_factor from the previous frame is active now; resize
            // the native viewport immediately instead of waiting for a
            // zoom-factor comparison that can remain stale on Wayland.
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(W, H)));
        }

        // подгонка под маленький экран (3.5" панель и т.п.)
        if !self.placed {
            if let Some(size) = ctx.input(|i| i.viewport().monitor_size) {
                self.apply_scale(ctx);
                let zoom = self.fit_scale(Some(size));
                let sw = W * zoom;
                let sh = H * zoom;
                let pos = ((size - Vec2::new(sw, sh)) / 2.0).max(Vec2::ZERO);
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(Pos2::new(
                    pos.x, pos.y,
                )));
                self.placed = true;
            }
        }

        if self.show_flag.swap(false, Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            self.state = screen_state();
            self.last_rot = self.state.rotation.unwrap_or(0);
            self.set_status("READY", false);
        }

        if let Some(st) = self.state_slot.lock().unwrap().take() {
            let rot = st.rotation.unwrap_or(0);
            if self.status == "STARTING..." {
                self.status = if st.outputs.is_empty() {
                    st.error.clone()
                } else {
                    "READY".into()
                };
                self.status_err = st.outputs.is_empty();
                self.angle_f = rot as f32;
                self.last_rot = rot;
            }
            self.state = st;
            self.last_refresh = Instant::now();
            self.refresh_pending = false;
        }

        // состояние экрана опрашиваем в фоне, чтобы окно открывалось мгновенно
        if self.last_refresh.elapsed() > Duration::from_secs(2) && !self.refresh_pending {
            let slot = self.state_slot.clone();
            let ctx2 = ctx.clone();
            self.refresh_pending = true;
            std::thread::spawn(move || {
                let st = screen_state();
                *slot.lock().unwrap() = Some(st);
                ctx2.request_repaint();
            });
        }

        // после смены поворота окно не должно уехать за край
        let rot = self.state.rotation.unwrap_or(0);
        if rot != self.last_rot {
            self.last_rot = rot;
            if let Some(size) = ctx.input(|i| i.viewport().monitor_size) {
                let zoom = ctx.zoom_factor();
                let sw = W * zoom;
                let sh = H * zoom;
                let pos = ((size - Vec2::new(sw, sh)) / 2.0).max(Vec2::ZERO);
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(Pos2::new(
                    pos.x, pos.y,
                )));
            }
        }

        let dt = ctx.input(|i| i.stable_dt).min(0.1);
        self.scan_t += dt;
        if self.animating {
            let dur = 0.35;
            self.anim_t = (self.anim_t + dt / dur).min(1.0);
            // ease in-out
            let t = self.anim_t;
            let e = if t < 0.5 { 2.0 * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(2) / 2.0 };
            self.angle_f = self.anim_from + (self.anim_to - self.anim_from) * e;
            if self.anim_t >= 1.0 {
                self.animating = false;
            }
            ctx.request_repaint();
        } else {
            self.angle_f = self.state.rotation.unwrap_or(0) as f32;
        }
        ctx.request_repaint();
        if let Some(t) = self.close_at {
            if Instant::now() >= t {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F2)) {
            self.page = if self.page == Page::Display {
                Page::Appearance
            } else {
                Page::Display
            };
        }
        for (key, deg) in [
            (egui::Key::Num1, 90),
            (egui::Key::Num2, 180),
            (egui::Key::Num3, 270),
            (egui::Key::Num4, 0),
        ] {
            if ctx.input(|i| i.key_pressed(key)) {
                self.rotate(deg);
            }
        }

        self.draw_ui(ctx);
    }
}

// ----------------------------------------------------------------------------- запуск

type CtxSlot = Arc<std::sync::Mutex<Option<egui::Context>>>;

fn single_instance() -> Option<(Arc<AtomicBool>, CtxSlot)> {
    use std::os::unix::net::{UnixListener, UnixStream};

    let dir = cache_dir();
    let _ = std::fs::create_dir_all(&dir);
    let sock = dir.join("show.sock");

    if let Ok(mut s) = UnixStream::connect(&sock) {
        let _ = s.write_all(b"show");
        return None;
    }
    let _ = std::fs::remove_file(&sock);
    let listener = UnixListener::bind(&sock).ok()?;

    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    let ctx_slot: CtxSlot = Arc::new(std::sync::Mutex::new(None));
    let ctx_clone = ctx_slot.clone();
    std::thread::spawn(move || {
        for conn in listener.incoming() {
            if conn.is_ok() {
                f.store(true, Ordering::SeqCst);
                if let Some(ctx) = ctx_clone.lock().unwrap().as_ref() {
                    ctx.request_repaint();
                }
            }
        }
    });
    Some((flag, ctx_slot))
}

fn main() -> eframe::Result {
    // --rotate DEG: применить поворот без окна (для скриптов и проверки)
    if let Some(pos) = std::env::args().position(|a| a == "--rotate") {
        let deg: i32 = std::env::args()
            .nth(pos + 1)
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        let st = screen_state();
        match apply_rotation(deg, &st) {
            Ok(()) => println!("ok {deg}"),
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }

    let (show_flag, ctx_slot) = match single_instance() {
        Some(v) => v,
        None => return Ok(()),
    };

    let start_scale = Config::load().scale.clamp(0.6, 1.4);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([W * start_scale, H * start_scale])
            .with_resizable(true)
            .with_decorations(false)
            .with_always_on_top()
            .with_title("DispCoup"),
        ..Default::default()
    };

    eframe::run_native(
        "DispCoup",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, show_flag, ctx_slot)))),
    )
}
