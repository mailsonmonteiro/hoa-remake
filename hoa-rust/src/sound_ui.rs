//! The speaker button (one click mutes) and the volume panel (change 21).
//! They sit in the top right corner of every screen, left of the battle's own
//! buttons, and take their clicks before the screen under them does.

use crate::audio::{Player, Settings, Sfx, play};
use crate::draw::*;
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Bar {
    Music,
    Effects,
}

#[derive(Default)]
pub struct SoundUi {
    open: bool,
    drag: Option<Bar>,
    /// Lets a slider click through once per move, to hear the new loudness.
    heard: f32,
}

const SIZE: f32 = 28.0;
const TRACK_W: f32 = 118.0;

fn speaker_rect(battle: bool) -> Rect {
    Rect::new(if battle { 632.0 } else { 736.0 }, 6.0, SIZE, SIZE)
}

fn slider_rect(battle: bool) -> Rect {
    let s = speaker_rect(battle);
    Rect::new(s.x + SIZE + 4.0, s.y, SIZE, SIZE)
}

fn panel_rect(battle: bool) -> Rect {
    let s = slider_rect(battle);
    Rect::new((s.x + SIZE - 216.0).max(4.0), s.y + SIZE + 8.0, 216.0, 74.0)
}

fn track_rect(battle: bool, b: Bar) -> Rect {
    let p = panel_rect(battle);
    Rect::new(p.x + 78.0, p.y + if b == Bar::Music { 14.0 } else { 44.0 }, TRACK_W, 16.0)
}

impl SoundUi {
    /// Returns the click if it wasn't on the sound buttons.
    pub fn input(&mut self, player: &mut Player, battle: bool, mouse: Vec2, click: bool) -> bool {
        let mut s = player.settings;
        if is_key_pressed(KeyCode::Q) {
            s.muted = !s.muted;
        }
        let mut mine = false;
        if click && speaker_rect(battle).contains(mouse) {
            s.muted = !s.muted;
            mine = true;
        } else if click && slider_rect(battle).contains(mouse) {
            self.open = !self.open;
            play(Sfx::Click);
            mine = true;
        } else if click && self.open {
            for b in [Bar::Music, Bar::Effects] {
                let t = track_rect(battle, b);
                if Rect::new(t.x - 8.0, t.y - 7.0, t.w + 16.0, t.h + 14.0).contains(mouse) {
                    self.drag = Some(b);
                    self.heard = -1.0;
                }
            }
            // A click elsewhere closes the panel and still counts there.
            mine = panel_rect(battle).contains(mouse);
            self.open = mine;
        }
        if !is_mouse_button_down(MouseButton::Left) {
            if self.drag == Some(Bar::Effects) {
                play(Sfx::Click);
            }
            self.drag = None;
        }
        if let Some(b) = self.drag {
            let t = track_rect(battle, b);
            let v = ((mouse.x - t.x) / t.w).clamp(0.0, 1.0);
            match b {
                Bar::Music => s.music = v,
                Bar::Effects => s.effects = v,
            }
            // Moving a slider means you want to hear it.
            if v != self.heard {
                self.heard = v;
                s.muted = false;
            }
        }
        player.set(s);
        click && !mine
    }

    pub fn draw(&self, s: Settings, battle: bool, mouse: Vec2) {
        for r in [speaker_rect(battle), slider_rect(battle)] {
            draw_rectangle(r.x, r.y + 3.0, r.w, r.h, WOOD_DARK);
            let hover = r.contains(mouse);
            draw_rectangle(r.x, r.y, r.w, r.h, if hover { Color::new(0.62, 0.42, 0.22, 1.0) } else { Color::new(0.50, 0.33, 0.17, 1.0) });
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, INK);
        }
        speaker(speaker_rect(battle), s.muted);
        let r = slider_rect(battle);
        for (i, k) in [0.65, 0.3, 0.5].into_iter().enumerate() {
            let x = r.x + 8.0 + i as f32 * 6.0;
            draw_line(x, r.y + 6.0, x, r.y + 22.0, 2.0, PARCHMENT);
            draw_rectangle(x - 2.5, r.y + 6.0 + 14.0 * k, 5.0, 4.0, GILT);
        }
        if !self.open {
            return;
        }
        panel(panel_rect(battle));
        for (b, name, v) in [(Bar::Music, "Music", s.music), (Bar::Effects, "Effects", s.effects)] {
            let t = track_rect(battle, b);
            let y = t.y + t.h / 2.0;
            text(name, t.x - 66.0, y + 5.0, 18.0, INK);
            draw_rectangle(t.x, y - 3.0, t.w, 6.0, Color::new(0.75, 0.64, 0.46, 1.0));
            draw_rectangle(t.x, y - 3.0, t.w * v, 6.0, if s.muted { WOOD } else { ARCANE });
            draw_circle(t.x + t.w * v, y, 8.0, INK);
            draw_circle(t.x + t.w * v, y, 6.0, if self.drag == Some(b) { GILT } else { WHITE });
        }
    }
}

fn speaker(r: Rect, muted: bool) {
    let c = vec2(r.x + 11.0, r.y + r.h / 2.0);
    let col = if muted { Color::new(0.75, 0.70, 0.62, 1.0) } else { PARCHMENT };
    draw_rectangle(c.x - 5.0, c.y - 3.5, 5.0, 7.0, col);
    draw_triangle(vec2(c.x - 3.0, c.y), vec2(c.x + 4.0, c.y - 8.0), vec2(c.x + 4.0, c.y + 8.0), col);
    if muted {
        let red = Color::new(1.0, 0.42, 0.34, 1.0);
        draw_line(c.x + 6.5, c.y - 4.0, c.x + 13.5, c.y + 4.0, 2.5, red);
        draw_line(c.x + 6.5, c.y + 4.0, c.x + 13.5, c.y - 4.0, 2.5, red);
    } else {
        for k in [4.5, 8.5] {
            for i in -2..2 {
                let at = |i: i32| c + vec2(3.0, 0.0) + Vec2::from_angle(i as f32 * 0.4) * k;
                let (a, b) = (at(i), at(i + 1));
                draw_line(a.x, a.y, b.x, b.y, 2.0, col);
            }
        }
    }
}
