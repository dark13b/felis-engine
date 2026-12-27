//! Fixed-step domestic cat simulator. Metres, Y up, +X forward and +Z right.
mod body;
mod gait;
pub mod qa;
pub use body::*;
pub use gait::*;
pub use glam::{Quat, Vec3};
pub use serde_json;
pub const HZ: usize = 120;
pub const DT: f32 = 1.0 / HZ as f32;
pub const END: usize = 15 * HZ;
pub const PAWS: [&str; 4] = ["LF", "RF", "LH", "RH"];

#[derive(Clone, Copy, Default, serde::Serialize, Debug)]
pub struct Intent {
    pub speed: f32,
    pub turn: f32,
    pub look: f32,
    pub sit: f32,
}
impl Intent {
    pub fn valid(self) -> bool {
        [self.speed, self.turn, self.look, self.sit]
            .iter()
            .all(|x| x.is_finite())
    }
}
pub fn smooth(u: f32) -> f32 {
    let t = u.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn stage(t: f32) -> &'static str {
    match t {
        t if t < 1.5 => "Orient",
        t if t < 6. => "Walk 2 m",
        t if t < 7.5 => "Turn 90°",
        t if t < 9.5 => "Front crossing",
        t if t < 11.5 => "Listen",
        t if t < 13.5 => "Rear crossing",
        _ => "Settle",
    }
}
pub fn experiment(t: f32) -> Intent {
    let pulse = |a: f32, b: f32, r: f32| smooth((t - a) / r) * smooth((b - t) / r) / (b - a - r);
    Intent {
        speed: 2. * pulse(1.5, 6., 0.5)
            + 0.64 * pulse(7.5, 9.5, 0.4)
            + 0.64 * pulse(11.5, 13.5, 0.4),
        turn: std::f32::consts::FRAC_PI_2 * pulse(6., 7.5, 0.3),
        look: 0.46 * pulse(0.3, 1.5, 0.4) - 0.92 * pulse(9.5, 11.5, 0.55),
        sit: smooth((t - 13.65) / 1.1),
    }
}
#[derive(Clone, Copy, serde::Serialize, Debug)]
pub struct Settings {
    pub scale: f32,
    pub stride: f32,
    pub lift: f32,
    pub height: f32,
    pub memory: bool,
    pub lock: bool,
    pub dynamics: bool,
    pub articulate: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            scale: 1.,
            stride: 0.32,
            lift: 0.032,
            height: 0.055,
            memory: true,
            lock: true,
            dynamics: true,
            articulate: true,
        }
    }
}
impl Settings {
    pub fn valid(self) -> bool {
        (0.85..=1.15).contains(&self.scale)
            && (0.24..=0.38).contains(&self.stride)
            && (0.018..=0.06).contains(&self.lift)
            && (0.0..=0.09).contains(&self.height)
    }
}
#[derive(Clone, serde::Serialize)]
pub struct Frame {
    pub tick: usize,
    pub root: Vec3,
    pub yaw: f32,
    pub speed: f32,
    pub phase: f32,
    pub memory: bool,
    pub contacts: [bool; 4],
    pub paws: [Vec3; 4],
    pub rig: Rig,
    pub mass_center: Vec3,
}
#[derive(Clone)]
pub struct Engine {
    pub settings: Settings,
    pub tick: usize,
    pub root: Vec3,
    pub yaw: f32,
    pub intent: Intent,
    pub phase: f32,
    pub feet: [Foot; 4],
    pub seen: Option<f32>,
    pub lean: f32,
    lean_rate: f32,
    pub sit: f32,
}
impl Engine {
    pub fn new(settings: Settings) -> Self {
        assert!(settings.valid());
        Self {
            settings,
            tick: 0,
            root: Vec3::ZERO,
            yaw: 0.,
            intent: Intent::default(),
            phase: 0.,
            feet: std::array::from_fn(|i| Foot::at(home(i) * settings.scale)),
            seen: None,
            lean: 0.,
            lean_rate: 0.,
            sit: 0.,
        }
    }
    pub fn advance(&mut self) {
        self.step(experiment((self.tick as f32 + 0.5) * DT))
    }
    pub fn step(&mut self, mut intent: Intent) {
        if !intent.valid() {
            return;
        }
        intent.speed = intent.speed.clamp(0., 0.8);
        intent.turn = intent.turn.clamp(-2., 2.);
        intent.look = intent.look.clamp(-1., 1.);
        intent.sit = if intent.speed > 0.01 || intent.turn.abs() > 0.02 {
            0.
        } else {
            intent.sit.clamp(0., 1.)
        };
        let accel = (intent.speed - self.intent.speed) / DT;
        self.intent = intent;
        self.sit += (intent.sit - self.sit) * 0.12;
        self.tick += 1;
        self.yaw += self.intent.turn * DT;
        self.root += Quat::from_rotation_y(self.yaw) * Vec3::X * intent.speed * DT;
        // Critically damped load-transfer proxy.
        let target = if self.settings.dynamics {
            (-accel * 0.003).clamp(-0.012, 0.012)
        } else {
            0.
        };
        self.lean_rate += (324. * (target - self.lean) - 36. * self.lean_rate) * DT;
        self.lean += self.lean_rate * DT;
        self.gait();
    }
    pub fn frame(&self) -> Frame {
        let rig = self.rig();
        Frame {
            tick: self.tick,
            root: self.root,
            yaw: self.yaw,
            speed: self.intent.speed,
            phase: self.phase,
            contacts: self.feet.map(|f| !f.swinging()),
            paws: self.feet.map(|f| f.pos),
            memory: self.seen.is_some(),
            mass_center: rig.shoulders * 0.43
                + rig.pelvis * 0.37
                + rig.head * 0.12
                + self.root * 0.08,
            rig,
        }
    }
}
pub fn replay(settings: Settings, tick: usize) -> Engine {
    let mut e = Engine::new(settings);
    for _ in 0..tick.min(END) {
        e.advance()
    }
    e
}
mod shape;
pub use shape::*;
