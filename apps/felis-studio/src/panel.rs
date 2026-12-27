use super::*;
use bevy_egui::egui::{self, pos2, vec2, Color32 as C, RichText as R};
const MINT: C = C::from_rgb(99, 235, 199);
const SOFT: C = C::from_rgb(149, 176, 191);
const AMBER: C = C::from_rgb(255, 185, 81);
fn label(ui: &mut egui::Ui, s: &str) {
    ui.add_space(9.);
    ui.label(R::new(s).monospace().color(SOFT).size(11.));
    ui.add_space(3.);
}
pub fn controls(mut lab: ResMut<Lab>, mut contexts: EguiContexts) {
    let ctx = contexts.ctx_mut();
    let l = &mut *lab;
    let t = l.cat.tick as f32 * DT;
    let mut settings = l.cat.settings;
    let old = settings;
    let mut seek = None;
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = C::from_rgb(18, 28, 37);
    visuals.selection.bg_fill = C::from_rgb(24, 90, 84);
    visuals.widgets.inactive.bg_fill = C::from_rgb(39, 55, 67);
    visuals.widgets.inactive.fg_stroke.color = C::from_rgb(208, 224, 235);
    visuals.widgets.hovered.bg_fill = C::from_rgb(38, 93, 92);
    ctx.set_visuals(visuals);
    egui::TopBottomPanel::top("top")
        .exact_height(53.)
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(12.);
                ui.label(R::new("FELIS").size(21.).strong().color(MINT));
                ui.label(R::new("STUDIO").size(20.).color(C::WHITE));
                ui.add_space(22.);
                ui.separator();
                ui.add_space(18.);
                ui.label(
                    R::new("001   /   WALK & OBSTACLE MEMORY")
                        .monospace()
                        .color(SOFT),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(15.);
                    ui.label(
                        R::new("v0.1   •   RESEARCH PREVIEW")
                            .monospace()
                            .color(SOFT),
                    );
                    ui.add_space(15.);
                    ui.label(
                        R::new(if l.manual { "Manual" } else { stage(t) })
                            .strong()
                            .size(16.)
                            .color(MINT),
                    );
                });
            });
        });
    egui::SidePanel::left("lab")
        .exact_width(258.)
        .resizable(false)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(7., 6.);
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.set_width(236.);
                label(ui, "01    PLAYBACK");
                ui.horizontal(|ui| {
                    if ui
                        .add_sized(
                            [88., 27.],
                            egui::Button::new(if l.running { "Pause" } else { "Play" }),
                        )
                        .clicked()
                    {
                        if !l.manual && l.cat.tick == END {
                            seek = Some(0)
                        }
                        l.running = !l.running;
                    }
                    if ui.button("Replay").clicked() {
                        seek = Some(0);
                        l.running = true
                    }
                    if ui.button("+1 tick").clicked() {
                        l.running = false;
                        seek = Some((l.cat.tick + 1).min(END))
                    }
                });
                ui.horizontal(|ui| {
                    for r in [0.1, 0.25, 0.5, 1., 2.] {
                        ui.selectable_value(&mut l.rate, r, format!("{r}x"));
                    }
                });
                label(ui, "02    STUDY LAYERS");
                ui.horizontal(|ui| {
                    ui.checkbox(&mut l.skin, "Coat");
                    ui.checkbox(&mut l.bones, "Rig");
                    ui.checkbox(&mut l.pads, "Paws");
                });
                ui.checkbox(&mut l.ghost, "Compare memory off (gold)");
                if ui.button("Isolate skeleton").clicked() {
                    l.skin = false;
                    l.bones = true;
                }
                label(ui, "03    GAIT & TERRAIN");
                ui.spacing_mut().slider_width = 96.;
                ui.add(egui::Slider::new(&mut settings.scale, 0.85..=1.15).text("Scale"));
                ui.add(egui::Slider::new(&mut settings.stride, 0.24..=0.38).text("Stride m"));
                ui.add(egui::Slider::new(&mut settings.lift, 0.018..=0.06).text("Lift m"));
                ui.add(egui::Slider::new(&mut settings.height, 0.0..=0.09).text("Sill m"));
                ui.checkbox(&mut settings.memory, "Remember obstacle");
                ui.checkbox(&mut settings.lock, "Lock planted paws");
                ui.checkbox(&mut settings.articulate, "Shoulder & spine motion");
                ui.checkbox(&mut settings.dynamics, "Load transfer");
                label(ui, "04    VIEW");
                ui.horizontal(|ui| {
                    for (a, name) in [
                        (0., "Side"),
                        (1.57, "Front"),
                        (3.14, "Left"),
                        (0.58, "Orbit"),
                    ] {
                        if ui.button(name).clicked() {
                            l.angle = a;
                        }
                    }
                });
                ui.add(egui::Slider::new(&mut l.elevation, 0.02..=1.5).text("Pitch"));
                ui.add(egui::Slider::new(&mut l.zoom, 0.7..=3.2).text("Distance"));
                label(ui, "05    DIRECT CONTROL");
                ui.label("W walk   A / D turn   S sit");
                ui.label("Space pause   R replay   ← → orbit");
                ui.add(egui::Slider::new(&mut l.move_speed, 0.15..=0.75).text("m/s"));
                ui.collapsing("Plot route   /   click to add targets", |ui| {
                    let (r, resp) = ui.allocate_exact_size(vec2(221., 116.), egui::Sense::click());
                    let origin = r.center() + vec2(-50., 25.);
                    let xy = |v: Vec3| origin + vec2(v.x, v.z) * 50.;
                    ui.painter().rect_filled(r, 4., C::from_rgb(36, 56, 66));
                    ui.painter().circle_filled(xy(l.cat.root), 4., MINT);
                    ui.painter().line_segment(
                        [
                            xy(Vec3::new(1.45, 0., SILL_Z)),
                            xy(Vec3::new(2.55, 0., SILL_Z)),
                        ],
                        (2., AMBER),
                    );
                    for p in &l.path {
                        ui.painter().circle_filled(xy(*p), 3., AMBER);
                    }
                    if let Some(p) = resp.interact_pointer_pos() {
                        let v = (p - origin) / 50.;
                        l.manual = true;
                        l.running = true;
                        l.path.push(Vec3::new(v.x, 0., v.y));
                    }
                    if ui.button("Clear targets").clicked() {
                        l.path.clear()
                    }
                });
                if ui
                    .button(if l.record.is_some() {
                        "End recording"
                    } else {
                        "Record JSONL"
                    })
                    .clicked()
                {
                    use std::io::Write;
                    if let Some(mut w) = l.record.take() {
                        if w.flush().is_err() {
                            l.message = "Could not flush file".into()
                        }
                    } else {
                        let name = format!(
                            "run-{}.jsonl",
                            std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_millis()
                        );
                        match std::fs::File::create_new(&name) {
                            Ok(f) => {
                                l.record = Some(std::io::BufWriter::new(f));
                                l.message = name
                            }
                            Err(e) => l.message = e.to_string(),
                        }
                    }
                }
                ui.label(&l.message);
            });
        });
    egui::TopBottomPanel::bottom("trace")
        .exact_height(126.)
        .show(ctx, |ui| {
            ui.add_space(6.);
            ui.horizontal(|ui| {
                ui.label(
                    R::new(format!("{t:05.2} s     {:04}   /   120 Hz", l.cat.tick))
                        .monospace()
                        .color(MINT),
                );
                ui.add_space(22.);
                ui.label(format!(
                    "{:.2} m/s      Yaw {:.0}°",
                    l.cat.intent.speed,
                    l.cat.yaw.to_degrees()
                ));
                ui.add_space(15.);
                ui.label(
                    R::new(if l.cat.seen.is_some() {
                        "Sill in memory"
                    } else {
                        "No stored obstacle"
                    })
                    .color(AMBER),
                );
                if l.manual {
                    ui.label("Manual   /   trace shows 001");
                }
            });
            ui.add_space(6.);
            let (r, response) = ui.allocate_exact_size(
                vec2(ui.available_width(), 83.),
                egui::Sense::click_and_drag(),
            );
            let x = |i: usize| r.left() + 38. + (r.width() - 48.) * i as f32 / END as f32;
            let paint = ui.painter();
            for (i, name) in PAWS.iter().enumerate() {
                let y = r.top() + i as f32 * 19. + 9.;
                paint.text(
                    pos2(r.left() + 8., y),
                    egui::Align2::LEFT_CENTER,
                    *name,
                    egui::FontId::monospace(12.),
                    if l.cat.feet[i].swinging() {
                        AMBER
                    } else {
                        MINT
                    },
                );
                let mut a = 0;
                for j in 1..=END {
                    if j == END || l.track[j][i] != l.track[a][i] {
                        let c = if l.track[a][i] {
                            C::from_rgb(51, 139, 128)
                        } else {
                            C::from_rgb(44, 60, 75)
                        };
                        paint.rect_filled(
                            egui::Rect::from_min_max(pos2(x(a), y - 6.), pos2(x(j), y + 6.)),
                            2.,
                            c,
                        );
                        a = j;
                    }
                }
            }
            if !l.manual {
                let px = x(l.cat.tick);
                paint.line_segment([pos2(px, r.top()), pos2(px, r.bottom())], (2., C::WHITE));
            }
            if let Some(pt) = response.interact_pointer_pos() {
                seek = Some(((pt.x - x(0)) / (x(END) - x(0)) * END as f32) as usize);
                l.running = false;
            }
        });
    if (
        old.scale,
        old.stride,
        old.lift,
        old.height,
        old.memory,
        old.lock,
        old.articulate,
        old.dynamics,
    ) != (
        settings.scale,
        settings.stride,
        settings.lift,
        settings.height,
        settings.memory,
        settings.lock,
        settings.articulate,
        settings.dynamics,
    ) {
        l.cat.settings = settings;
        l.track();
        seek = Some(l.cat.tick.min(END));
    }
    if let Some(tick) = seek {
        l.seek(tick.min(END))
    }
}
