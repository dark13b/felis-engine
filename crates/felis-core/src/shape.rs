//! Original procedural study model shared by the viewport and export tools.
use super::*;

#[derive(Clone, Copy, serde::Serialize)]
pub struct Part {
    pub center: Vec3,
    pub rotation: Quat,
    pub radii: Vec3,
    pub paint: usize,
    pub ear: bool,
}
pub const COLORS: [[u8; 3]; 9] = [
    [188, 100, 54],
    [247, 220, 180],
    [100, 49, 33],
    [33, 24, 26],
    [155, 190, 117],
    [212, 128, 114],
    [255, 249, 234],
    [212, 136, 76],
    [159, 75, 44],
];
fn oval(c: Vec3, q: Quat, r: [f32; 3], paint: usize) -> Part {
    Part {
        center: c,
        rotation: q,
        radii: Vec3::from(r),
        paint,
        ear: false,
    }
}
fn muscle(a: Vec3, b: Vec3, w: f32, d: f32, pad: f32, paint: usize) -> Part {
    oval(
        (a + b) * 0.5,
        Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y)),
        [w, a.distance(b) * 0.5 + pad, d],
        paint,
    )
}
impl Frame {
    pub fn parts(&self) -> Vec<Part> {
        let mut v = Vec::with_capacity(124);
        let rig = &self.rig;
        let s = rig.size;
        let body = Quat::from_rotation_y(self.yaw);
        let f = body * Vec3::X;
        let y = Vec3::Y;
        let coat = 0;
        let cream = 1;
        let a = rig.pelvis;
        let b = rig.shoulders;
        let torso = Quat::from_rotation_arc(f, (b - a).normalize()) * body;
        let mid = rig.spine[3];
        v.push(oval(
            mid - y * 0.037 * s,
            torso,
            [0.207 * s, 0.084 * s, 0.076 * s],
            coat,
        ));
        v.push(oval(
            a - y * 0.029 * s,
            torso,
            [0.089 * s, 0.086 * s, 0.078 * s],
            coat,
        ));
        v.push(oval(
            b - y * 0.039 * s,
            torso,
            [0.092 * s, (0.096 + rig.breath * 0.002) * s, 0.076 * s],
            coat,
        ));
        v.push(muscle(
            b - y * 0.021 * s,
            rig.head,
            0.067 * s,
            0.062 * s,
            0.031 * s,
            coat,
        ));
        v.push(muscle(
            b + f * 0.061 * s - y * 0.076 * s,
            rig.head + f * 0.01 * s,
            0.041 * s,
            0.046 * s,
            0.009 * s,
            cream,
        ));
        for (i, leg) in rig.legs.iter().enumerate() {
            let [hip, knee, ankle, paw] = *leg;
            let front = i < 2;
            let facing = body * Quat::from_rotation_z(-0.08);
            let w = if front { 0.039 } else { 0.048 };
            v.push(muscle(hip, knee, w * s, w * 0.82 * s, 0.034 * s, coat));
            v.push(muscle(
                knee,
                ankle,
                if front { 0.022 } else { 0.03 } * s,
                0.022 * s,
                0.018 * s,
                coat,
            ));
            v.push(muscle(ankle, paw, 0.015 * s, 0.015 * s, 0.01 * s, cream));
            v.push(oval(
                paw + f * 0.008 * s,
                facing,
                [0.031 * s, 0.014 * s, 0.02 * s],
                cream,
            ));
            for j in -1..=1 {
                v.push(oval(
                    paw + (f * 0.029 + body * Vec3::Z * (j as f32 * 0.011) - y * 0.004) * s,
                    body,
                    [0.012 * s, 0.009 * s, 0.007 * s],
                    cream,
                ));
            }
        }
        let mut from = a + y * 0.02 * s;
        for (i, &point) in rig.tail.iter().enumerate() {
            let w = (0.021 - i as f32 * 0.0006) * s;
            let color = match i {
                13 => 1,
                5 | 8 | 11 | 12 => 2,
                _ => 0,
            };
            v.push(muscle(from, point, w, w, w * 1.2, color));
            from = point;
        }
        let q = rig.gaze;
        let local = |x, y, z| rig.head + q * Vec3::new(x, y, z) * s;
        let part = |x, y, z, r: [f32; 3], color| oval(local(x, y, z), q, r.map(|a| a * s), color);
        v.push(part(0., 0., 0., [0.069, 0.065, 0.076], 7));
        v.push(part(0.036, -0.032, 0., [0.044, 0.03, 0.055], cream));
        for side in [-1., 1.] {
            let ear_q = q * Quat::from_rotation_x(0.31 * side) * Quat::from_rotation_z(0.2);
            for (x, h, w, color) in [(-0.011, 0.043, 0.035, 2), (0.000, 0.032, 0.022, 5)] {
                let mut ear = oval(
                    local(x, 0.066, 0.048 * side),
                    ear_q,
                    [w * 0.61 * s, h * s, w * s],
                    color,
                );
                ear.ear = true;
                v.push(ear);
            }
            let open = (1. - rig.blink).max(0.04);
            for (x, z, w, h, d, color) in [
                (0.054, 0.034, 0.009, 0.016, 0.015, 3),
                (0.056, 0.035, 0.009, 0.014, 0.013, 4),
                (0.063, 0.036, 0.003, 0.013, 0.004, 3),
                (0.066, 0.032, 0.002, 0.003, 0.0025, 6),
            ] {
                v.push(part(
                    x,
                    0.006 + if color == 6 { 0.005 } else { 0. },
                    z * side,
                    [w, h * open, d],
                    color,
                ));
            }
            v.push(part(
                0.065,
                -0.019,
                0.016 * side,
                [0.023, 0.019, 0.023],
                cream,
            ));
            for k in 0..3 {
                let t = k as f32 - 1.;
                v.push(muscle(
                    local(0.077, -0.02 + 0.005 * t, 0.024 * side),
                    local(0.088 - 0.015 * t, -0.025 + 0.016 * t, 0.105 * side),
                    0.00062 * s,
                    0.00062 * s,
                    0.,
                    6,
                ));
                let mut stripe = part(
                    0.034 - 0.014 * k as f32,
                    0.047,
                    0.022 * side,
                    [0.0045, 0.007, 0.006],
                    8,
                );
                stripe.rotation = q * Quat::from_rotation_z(-0.52);
                v.push(stripe);
            }
        }
        v.push(part(0.085, -0.009, 0., [0.008, 0.006, 0.011], 3));
        v
    }
}
