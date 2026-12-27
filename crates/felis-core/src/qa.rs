use super::*;
use rapier3d::parry::query::intersection_test;
use rapier3d::prelude::{ColliderBuilder, Isometry};
#[derive(serde::Serialize, Debug)]
pub struct Score {
    pub settings: Settings,
    pub steps: [usize; 4],
    pub slip_p95_mm: f32,
    pub ground_max_mm: f32,
    pub sill_overlap_ticks: [usize; 4],
    pub chain_error_mm: f32,
    pub supported_min: usize,
    pub pause_straddles: bool,
    pub final_root: Vec3,
    pub final_yaw: f32,
    pub seated: bool,
}
pub fn measure(s: Settings) -> Score {
    let mut cat = Engine::new(s);
    let mut anchors = cat.feet.map(|f| f.pos);
    let mut slips = [0.0f32; 4];
    let mut samples = vec![];
    let mut last = [true; 4];
    let mut steps = [0; 4];
    let mut hits = [0; 4];
    let mut support = 4;
    let mut gap = 0f32;
    let mut error = 0f32;
    let mut pause = false;
    let sill = ColliderBuilder::cuboid(0.55, s.height / 2., HALF_WIDTH).build();
    let barrier = Isometry::translation(2., s.height / 2., SILL_Z);
    let r = 0.014 * s.scale;
    let pad = ColliderBuilder::ball(r).build();
    for t in 1..=END {
        cat.advance();
        let frame = cat.frame();
        support = support.min(frame.contacts.iter().filter(|&&b| b).count());
        if t == HZ * 10 {
            pause = frame.paws[..2].iter().all(|p| p.z < SILL_Z - HALF_WIDTH)
                && frame.paws[2..].iter().all(|p| p.z > SILL_Z + HALF_WIDTH)
                && frame.contacts.iter().all(|x| *x);
        }
        for i in 0..4 {
            let p = frame.paws[i];
            let contact = frame.contacts[i];
            if !last[i] && contact {
                steps[i] += 1;
                anchors[i] = p;
            }
            if last[i] && !contact {
                samples.push(slips[i]);
                slips[i] = 0.;
            }
            if contact {
                slips[i] = slips[i].max(anchors[i].distance(p));
            }
            last[i] = contact;
            gap = gap.max(-p.y);
            let ball = Isometry::translation(p.x, p.y + r, p.z);
            if s.height > 0.
                && intersection_test(&barrier, sill.shape(), &ball, pad.shape()).unwrap()
            {
                hits[i] += 1
            }
            let lengths = if i < 2 {
                [0.105, 0.132]
            } else {
                [0.119, 0.126]
            };
            for (bone, len) in frame.rig.legs[i].windows(2).zip(lengths) {
                error = error.max((bone[0].distance(bone[1]) - len * s.scale).abs());
            }
        }
    }
    samples.extend(slips);
    samples.sort_by(f32::total_cmp);
    Score {
        settings: s,
        steps,
        slip_p95_mm: samples[(samples.len() * 95).div_ceil(100) - 1] * 1000.,
        ground_max_mm: gap * 1000.,
        sill_overlap_ticks: hits,
        chain_error_mm: error * 1000.,
        supported_min: support,
        pause_straddles: pause,
        final_root: cat.root,
        final_yaw: cat.yaw,
        seated: cat.sit > 0.99,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route() {
        let r = measure(Settings::default());
        assert!(r.pause_straddles && r.seated);
        assert!(r.final_root.distance(Vec3::new(2., 0., -1.28)) < 0.001);
        assert!((r.final_yaw - std::f32::consts::FRAC_PI_2).abs() < 0.001);
        assert!(r.slip_p95_mm < 10. && r.ground_max_mm < 3. && r.chain_error_mm < 0.1);
        assert_eq!(r.sill_overlap_ticks, [0; 4], "{r:?}");
        assert!(r.supported_min >= 1, "{r:?}");
    }
    #[test]
    fn controls_detect_failure() {
        let unlocked = measure(Settings {
            lock: false,
            ..Default::default()
        });
        assert!(unlocked.slip_p95_mm > 10.);
        let blind = measure(Settings {
            memory: false,
            ..Default::default()
        });
        assert!(blind.sill_overlap_ticks[2..].iter().all(|x| *x > 0));
    }
    #[test]
    fn replay_rates() {
        let expected = replay(Settings::default(), END).frame();
        for fps in [30, 60, 120] {
            let mut cat = Engine::new(Settings::default());
            for _ in 0..15 * fps {
                for _ in 0..HZ / fps {
                    cat.advance()
                }
            }
            assert_eq!(cat.frame().paws, expected.paws);
        }
    }
}
#[test]
fn check_joint_heights() {
    let mut e = Engine::new(Settings::default());
    for k in 0..END {
        e.advance();
        for (i, l) in e.rig().legs.iter().enumerate() {
            assert!(
                l[1].y > 0.025 && l[2].y > 0.012,
                "Joint below floor at {k} paw {i}: {l:?}"
            );
        }
    }
}
