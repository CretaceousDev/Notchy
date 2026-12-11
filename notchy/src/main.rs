#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod media;
mod sys;

use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Id, Pos2, Rect, Rounding, Sense, Shape, Stroke, Ui,
    Vec2, ViewportCommand,
};
use media::{Cmd, MediaState};

const COLLAPSED: Vec2 = vec2(240.0, 34.0);
const EXPANDED: Vec2 = vec2(420.0, 124.0);
const COLLAPSE_DELAY: Duration = Duration::from_millis(350);

const GRAY: Color32 = Color32::from_gray(150);
const LIGHT: Color32 = Color32::from_gray(210);
const GREEN: Color32 = Color32::from_rgb(52, 199, 89);

struct Notchy {
    media: Arc<Mutex<MediaState>>,
    tx: mpsc::Sender<Cmd>,
    expanded: bool,
    last_inside: Instant,
    last_size: Vec2,
}

impl Notchy {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (media, tx) = media::spawn(cc.egui_ctx.clone());
        Self {
            media,
            tx,
            expanded: false,
            last_inside: Instant::now(),
            last_size: COLLAPSED,
        }
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let t: String = s.chars().take(max.saturating_sub(3)).collect();
        format!("{t}...")
    }
}

#[derive(Clone, Copy)]
enum Icon {
    Prev,
    Play,
    Pause,
    Next,
}

fn icon_button(ui: &mut Ui, center: Pos2, icon: Icon) -> bool {
    let rect = Rect::from_center_size(center, vec2(40.0, 36.0));
    let resp = ui.interact(rect, Id::new(("btn", icon as u8)), Sense::click());
    let col = if resp.hovered() { Color32::WHITE } else { LIGHT };
    let p = ui.painter();
    let tri = |pts: [Pos2; 3]| Shape::convex_polygon(pts.to_vec(), col, Stroke::NONE);
    let c = center;
    match icon {
        Icon::Play => {
            p.add(tri([c + vec2(-7.0, -10.0), c + vec2(-7.0, 10.0), c + vec2(10.0, 0.0)]));
        }
        Icon::Pause => {
            p.rect_filled(Rect::from_center_size(c + vec2(-5.0, 0.0), vec2(5.0, 18.0)), 1.0, col);
            p.rect_filled(Rect::from_center_size(c + vec2(5.0, 0.0), vec2(5.0, 18.0)), 1.0, col);
        }
        Icon::Next => {
            p.add(tri([c + vec2(-9.0, -8.0), c + vec2(-9.0, 8.0), c + vec2(5.0, 0.0)]));
            p.rect_filled(Rect::from_center_size(c + vec2(8.0, 0.0), vec2(3.0, 16.0)), 1.0, col);
        }
        Icon::Prev => {
            p.add(tri([c + vec2(9.0, -8.0), c + vec2(9.0, 8.0), c + vec2(-5.0, 0.0)]));
            p.rect_filled(Rect::from_center_size(c + vec2(-8.0, 0.0), vec2(3.0, 16.0)), 1.0, col);
        }
    }
    resp.clicked()
}

impl eframe::App for Notchy {
    fn clear_color(&self, _v: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::TRANSPARENT.to_array()
    }

    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        let ppp = ctx.pixels_per_point();

        // ---- hover detection via the global cursor (works even when unfocused) ----
        let (cx, cy) = sys::cursor_pos();
        let (cx, cy) = (cx / ppp, cy / ppp);
        let screen_w = sys::screen_width() / ppp;
        let left = (screen_w - self.last_size.x) / 2.0;
        let inside = cx >= left - 4.0
            && cx <= left + self.last_size.x + 4.0
            && cy >= 0.0
            && cy <= self.last_size.y + 4.0;

        if inside {
            self.expanded = true;
            self.last_inside = Instant::now();
        } else if self.expanded && self.last_inside.elapsed() > COLLAPSE_DELAY {
            self.expanded = false;
        }

        // ---- animate size + position ----
        let raw = ctx.animate_bool_with_time(Id::new("expand"), self.expanded, 0.20);
        let t = raw * raw * (3.0 - 2.0 * raw); // smoothstep
        let size = vec2(
            egui::lerp(COLLAPSED.x..=EXPANDED.x, t),
            egui::lerp(COLLAPSED.y..=EXPANDED.y, t),
        );
        if (size - self.last_size).abs().max_elem() > 0.25 || ctx.cumulative_pass_nr() < 3 {
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(size));
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos2(
                (screen_w - size.x) / 2.0,
                0.0,
            )));
            self.last_size = size;
        }

        // ---- draw ----
        let m = self.media.lock().unwrap().clone();
        let clock = chrono::Local::now().format("%H:%M").to_string();

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let r = egui::lerp(14.0..=26.0, t);
                ui.painter().rect_filled(
                    rect,
                    Rounding { nw: 0.0, ne: 0.0, sw: r, se: r },
                    Color32::BLACK,
                );

                if t < 0.5 {
                    // ----- collapsed pill -----
                    let cy = rect.center().y;
                    if m.has_session && !m.title.is_empty() {
                        let dot = if m.playing { GREEN } else { GRAY };
                        ui.painter().circle_filled(pos2(rect.left() + 20.0, cy), 4.0, dot);
                        ui.painter().text(
                            pos2(rect.left() + 34.0, cy),
                            Align2::LEFT_CENTER,
                            truncate(&m.title, 17),
                            FontId::proportional(12.5),
                            LIGHT,
                        );
                        ui.painter().text(
                            pos2(rect.right() - 18.0, cy),
                            Align2::RIGHT_CENTER,
                            &clock,
                            FontId::proportional(12.0),
                            GRAY,
                        );
                    } else {
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            &clock,
                            FontId::proportional(13.0),
                            LIGHT,
                        );
                    }
                } else {
                    // ----- expanded panel -----
                    let (title, artist) = if m.has_session && !m.title.is_empty() {
                        (truncate(&m.title, 34), truncate(&m.artist, 44))
                    } else {
                        ("Nothing playing".to_string(), String::new())
                    };
                    ui.painter().text(
                        pos2(rect.left() + 24.0, rect.top() + 28.0),
                        Align2::LEFT_CENTER,
                        title,
                        FontId::proportional(17.0),
                        Color32::WHITE,
                    );
                    ui.painter().text(
                        pos2(rect.left() + 24.0, rect.top() + 50.0),
                        Align2::LEFT_CENTER,
                        artist,
                        FontId::proportional(13.0),
                        GRAY,
                    );
                    ui.painter().text(
                        pos2(rect.right() - 44.0, rect.top() + 18.0),
                        Align2::RIGHT_CENTER,
                        &clock,
                        FontId::proportional(12.0),
                        GRAY,
                    );

                    // close button
                    let xr = Rect::from_center_size(pos2(rect.right() - 20.0, rect.top() + 18.0), vec2(20.0, 20.0));
                    let xresp = ui.interact(xr, Id::new("close"), Sense::click());
                    ui.painter().text(
                        xr.center(),
                        Align2::CENTER_CENTER,
                        "x",
                        FontId::proportional(13.0),
                        if xresp.hovered() { Color32::WHITE } else { GRAY },
                    );
                    if xresp.clicked() {
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }

                    // controls
                    let y = rect.bottom() - 30.0;
                    let mx = rect.center().x;
                    if icon_button(ui, pos2(mx - 56.0, y), Icon::Prev) {
                        let _ = self.tx.send(Cmd::Prev);
                    }
                    let mid = if m.playing { Icon::Pause } else { Icon::Play };
                    if icon_button(ui, pos2(mx, y), mid) {
                        let _ = self.tx.send(Cmd::Toggle);
                    }
                    if icon_button(ui, pos2(mx + 56.0, y), Icon::Next) {
                        let _ = self.tx.send(Cmd::Next);
                    }
                }
            });

        ctx.request_repaint_after(Duration::from_millis(40));
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(COLLAPSED)
            .with_position(pos2(sys::screen_width() / 2.0 - COLLAPSED.x / 2.0, 0.0))
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_resizable(false)
            .with_taskbar(false),
        ..Default::default()
    };
    eframe::run_native(
        "Notchy",
        options,
        Box::new(|cc| Ok(Box::new(Notchy::new(cc)))),
    )
}
