use super::*;
pub const SILL_Z: f32 = -0.64;
pub const HALF_WIDTH: f32 = 0.022;
pub fn home(i: usize) -> Vec3 {
    Vec3::new(
        if i < 2 { 0.153 } else { -0.153 },
        0.,
        if i % 2 == 0 { -0.048 } else { 0.048 },
    )
}
#[derive(Clone, Copy)]
pub struct Foot {
    pub pos: Vec3,
    start: Vec3,
    goal: Vec3,
    progress: f32,
    duration: f32,
    clearance: f32,
}
impl Foot {
    pub fn at(pos: Vec3) -> Self {
        Self {
            pos,
            start: pos,
            goal: pos,
            progress: 1.,
            duration: 0.2,
            clearance: 0.,
        }
    }
    pub fn swinging(&self) -> bool {
        self.progress < 1.
    }
    fn swing(&mut self, goal: Vec3, duration: f32, clearance: f32) {
        self.start = self.pos;
        self.goal = goal;
        self.progress = 0.;
        self.duration = duration;
        self.clearance = clearance;
    }
    fn update(&mut self) {
        self.progress = (self.progress + DT / self.duration).min(1.);
        let u = self.progress;
        self.pos = self.start.lerp(self.goal, smooth(u));
        self.pos.y = self.clearance * smooth(u / 0.22) * smooth((1. - u) / 0.22);
    }
}
impl Engine {
    pub(crate) fn gait(&mut self) {
        let s = self.settings;
        let turn = self.intent.turn;
        let speed = self.intent.speed;
        let rate = (speed + turn.abs() * 0.175 * s.scale) / (s.stride * s.scale);
        let moving = rate > 0.04;
        let last = self.phase;
        self.phase = (last + rate * DT).fract();
        let distance = self.root.z - SILL_Z;
        let near = (self.root.x - 2.).abs() < 0.55;
        if !near || distance.abs() > 0.46 || !s.memory || s.height == 0. {
            self.seen = None
        }
        if near && distance > 0.065 && distance < 0.44 && s.memory && s.height > 0. {
            self.seen = Some(s.height)
        }
        let mut airborne = self.feet.iter().filter(|foot| foot.swinging()).count();
        for (i, foot) in self.feet.iter_mut().enumerate() {
            let fold = if i >= 2 {
                0.136 * smooth(self.sit * 2.4)
            } else {
                0.
            };
            let offset = (home(i) + Vec3::X * fold) * s.scale;
            let center = self.root + Quat::from_rotation_y(self.yaw) * offset;
            let phase = [0.25, 0.75, 0., 0.5][i];
            let start = (phase - last + 1.).fract() < rate * DT;
            let settle = !moving && foot.pos.distance(center) > 0.011 * s.scale;
            if airborne < 2
                && !foot.swinging()
                && (settle || start || foot.pos.distance(center) > 0.124 * s.scale)
            {
                let duration = if moving {
                    (0.355 / rate).clamp(0.105, 0.27)
                } else {
                    0.18
                };
                let ahead = if moving {
                    duration + 0.28 / rate.max(1.)
                } else {
                    0.
                };
                let rot = Quat::from_rotation_y(self.yaw + turn * ahead);
                let mut goal = self.root + rot * (offset + Vec3::X * speed * ahead);
                let visible = near && (i < 2 || distance > 0.065);
                let h = if visible {
                    s.height
                } else {
                    self.seen.unwrap_or(0.)
                };
                let gap = HALF_WIDTH + 0.046 * s.scale;
                if h > 0. && (goal.z - SILL_Z).abs() < gap {
                    let dir = if moving {
                        (goal.z - foot.pos.z).signum()
                    } else {
                        (center.z - SILL_Z).signum()
                    };
                    goal.z = SILL_Z + dir * gap;
                }
                let crosses = (goal.z - SILL_Z) * (foot.pos.z - SILL_Z) < 0.;
                let lift = if crosses && h > 0. {
                    h + s.lift * s.scale
                } else if moving {
                    s.lift * s.scale
                } else {
                    0.012
                };
                if goal.distance(foot.pos) > 0.003 {
                    airborne += 1;
                    foot.swing(goal, duration, lift)
                }
            }
            if foot.swinging() {
                foot.update()
            } else if !s.lock && moving {
                foot.pos = foot.pos.lerp(center, 0.08)
            }
        }
    }
}
