use super::*;
use std::f32::consts::TAU;

#[derive(Clone, serde::Serialize)]
pub struct Rig {
    pub pelvis: Vec3,
    pub spine: [Vec3; 7],
    pub shoulders: Vec3,
    pub neck: Vec3,
    pub head: Vec3,
    pub gaze: Quat,
    pub legs: [[Vec3; 4]; 4],
    pub tail: [Vec3; 14],
    pub blink: f32,
    pub breath: f32,
    pub size: f32,
}

/// Analytic two-link solve in a sagittal bend plane. If the target is out of
/// reach, move the proximal anchor and preserve the distal contact.
fn solve(mut a: Vec3, c: Vec3, bend: Vec3, u: f32, v: f32) -> [Vec3; 3] {
    let axis = (c - a).normalize_or(Vec3::NEG_Y);
    let d = c.distance(a).clamp((u - v).abs() + 0.001, u + v - 0.001);
    a = c - axis * d;
    let x = (u * u - v * v + d * d) / (2. * d);
    let pole = (bend - axis * bend.dot(axis)).normalize_or(Vec3::Z);
    [a, a + axis * x + pole * (u * u - x * x).max(0.).sqrt(), c]
}
impl Engine {
    pub fn rig(&self) -> Rig {
        let s = self.settings.scale;
        let time = self.tick as f32 * DT;
        let angle = TAU * self.phase;
        let amp = if self.settings.articulate {
            ((self.intent.speed + self.intent.turn.abs() * 0.15) * 3.).min(1.)
        } else {
            0.
        };
        let rot = Quat::from_rotation_y(self.yaw);
        let f = rot * Vec3::X;
        let p = |x, y, z| self.root + rot * Vec3::new(x, y, z) * s;
        let sit = self.sit;
        let breath = (time * 3.3).sin();
        let lateral = angle.sin() * amp * 0.009;
        let bounce = (angle * 2.).cos() * amp * 0.006;
        let shoulders = p(
            0.136 - 0.009 * sit,
            0.261 + 0.018 * sit + 0.003 * breath + self.lean + bounce,
            lateral,
        );
        let pelvis = p(
            -0.153 - 0.026 * sit,
            0.251 - 0.125 * sit - self.lean - bounce,
            -lateral,
        );
        let spine = std::array::from_fn(|i| {
            let k = i as f32 / 6.;
            pelvis.lerp(shoulders, k)
                + rot
                    * Vec3::new(0., 0.013 + 0.022 * sit, amp * 0.025 * self.intent.turn)
                    * (4. * k * (1. - k) * s)
        });
        let gaze = rot
            * Quat::from_rotation_y(self.intent.look + 0.1 * self.intent.turn)
            * Quat::from_rotation_z(-0.065 + 0.07 * sit + 0.024 * (time * 2.).sin());
        let neck = shoulders + rot * Vec3::new(0.056 - 0.026 * sit, 0.044 + 0.018 * sit, 0.) * s;
        let head = neck + gaze * Vec3::new(0.057, 0.024, 0.) * s;
        let legs = std::array::from_fn(|i| {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let paw = self.feet[i].pos;
            let toe = paw + Vec3::Y * 0.014 * s;
            let front = i < 2;
            let anchor = if front { shoulders } else { pelvis };
            let delta = (paw - anchor).dot(f) / s;
            let a = anchor
                + rot
                    * Vec3::new(
                        if front { 0.24 * delta * amp } else { 0. },
                        if front { -0.023 } else { -0.015 },
                        side * 0.042,
                    )
                    * s;
            let ankle = if front {
                toe + rot * Vec3::new(-0.021, 0.047, 0.) * s
            } else {
                let angle = 0.58 + sit * 0.76;
                toe + rot * Vec3::new(-angle.sin(), angle.cos(), 0.) * 0.093 * s
            };
            let [a, b, c] = if front {
                solve(a, ankle, -f, 0.105 * s, 0.132 * s)
            } else {
                solve(a, ankle, f, 0.119 * s, 0.126 * s)
            };
            [a, b, c, toe]
        });
        let mut pt = pelvis + rot * Vec3::new(-0.035, 0.034, 0.) * s;
        let tail = std::array::from_fn(|i| {
            let u = i as f32 / 13.;
            let pitch =
                0.66 - 1.2 * u + 0.24 * (time * 1.9 - 3. * u).sin() - sit * (1.3 - 1.42 * u);
            let yaw =
                0.42 * (time * 1.6 - 2.3 * u).sin() * u - self.intent.turn * 0.2 + sit * 2.2 * u;
            let dir = Vec3::new(
                -pitch.cos() * yaw.cos(),
                pitch.sin(),
                pitch.cos() * yaw.sin(),
            );
            pt += rot * dir * (0.026 * s);
            pt.y = pt.y.max(0.02 * s);
            pt
        });
        let blink = (1. - ((time % 3.7) - 1.85).abs() / 0.085).max(0.);
        Rig {
            pelvis,
            spine,
            shoulders,
            neck,
            head,
            gaze,
            legs,
            tail,
            blink,
            breath,
            size: s,
        }
    }
}
