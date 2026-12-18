use eframe::egui::{self, Color32, FontId, Pos2, Rect, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Plus,
    Close,
    Palette,
    Gear,
    Sliders,
    Help,
    Keyboard,
}

/// Paints a vector icon centered inside `rect`, scaled to fit.
pub fn paint(painter: &egui::Painter, icon: Icon, rect: Rect, color: Color32) {
    let size = rect.width().min(rect.height());
    if size <= 1.0 {
        return;
    }
    let center = rect.center();
    let s = size / 16.0; // icons are authored on a 16x16 grid
    let stroke = Stroke::new((1.4 * s).max(1.1), color);

    match icon {
        Icon::Plus => {
            line(
                painter,
                center + vec2(-6.0, 0.0) * s,
                center + vec2(6.0, 0.0) * s,
                stroke,
            );
            line(
                painter,
                center + vec2(0.0, -6.0) * s,
                center + vec2(0.0, 6.0) * s,
                stroke,
            );
        }
        Icon::Close => {
            let d = 4.0;
            let st = Stroke::new((1.2 * s).max(1.0), color);
            line(
                painter,
                center + vec2(-d, -d) * s,
                center + vec2(d, d) * s,
                st,
            );
            line(
                painter,
                center + vec2(d, -d) * s,
                center + vec2(-d, d) * s,
                st,
            );
        }
        Icon::Palette => {
            // palette body: circle with thumb hole
            let body = center + vec2(0.0, 0.5) * s;
            painter.circle_stroke(body, 6.5 * s, stroke);
            painter.circle_filled(center + vec2(-3.0, -1.5) * s, 1.3 * s, color);
            painter.circle_filled(center + vec2(2.5, -3.5) * s, 1.3 * s, color);
            painter.circle_filled(center + vec2(4.5, 1.0) * s, 1.3 * s, color);
            painter.circle_filled(center + vec2(-1.0, 3.0) * s, 1.3 * s, color);
            // thumb hole
            painter.circle_stroke(center + vec2(0.0, 0.5) * s, 2.0 * s, stroke);
        }
        Icon::Gear => {
            let c = center;
            painter.circle_stroke(c, 4.2 * s, stroke);
            painter.circle_stroke(c, 1.8 * s, stroke);
            for i in 0..8 {
                let angle = i as f32 * std::f32::consts::TAU / 8.0;
                let dir = vec2(angle.cos(), angle.sin());
                let p0 = c + dir * 4.6 * s;
                let p1 = c + dir * 7.0 * s;
                line(painter, p0, p1, stroke);
            }
        }
        Icon::Sliders => {
            for (i, y) in [-4.0f32, 0.0, 4.0].iter().enumerate() {
                let yy = y * s;
                line(
                    painter,
                    center + vec2(-6.5, *y) * s,
                    center + vec2(6.5, *y) * s,
                    stroke,
                );
                let knob_x = match i {
                    0 => -2.0,
                    1 => 1.5,
                    _ => 3.5,
                };
                painter.circle_filled(
                    center + vec2(knob_x, 0.0) * s + vec2(0.0, yy),
                    1.6 * s,
                    color,
                );
                painter.circle_stroke(
                    center + vec2(knob_x, 0.0) * s + vec2(0.0, yy),
                    1.6 * s,
                    stroke,
                );
            }
        }
        Icon::Help => {
            painter.circle_stroke(center, 6.5 * s, stroke);
            painter.text(
                center + vec2(0.0, 0.5) * s,
                egui::Align2::CENTER_CENTER,
                "?",
                FontId::proportional(11.0 * s),
                color,
            );
        }
        Icon::Keyboard => {
            // Keyboard body with a couple of key rows and a space bar.
            let body = Rect::from_center_size(center, egui::vec2(13.0, 9.0) * s);
            painter.rect_stroke(body, 2.0, stroke, egui::StrokeKind::Inside);
            for i in 0..4 {
                let x = -4.5 + i as f32 * 3.0;
                painter.rect_filled(
                    Rect::from_center_size(
                        center + vec2(x, -1.7) * s,
                        egui::vec2(1.7, 1.7) * s,
                    ),
                    0.3,
                    color,
                );
            }
            painter.rect_filled(
                Rect::from_center_size(center + vec2(0.0, 1.8) * s, egui::vec2(6.0, 1.7) * s),
                0.4,
                color,
            );
        }
    }
}

fn line(painter: &egui::Painter, a: Pos2, b: Pos2, stroke: Stroke) {
    painter.line_segment([a, b], stroke);
}

fn vec2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
