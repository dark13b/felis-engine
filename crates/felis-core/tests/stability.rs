use felis_core::*;
#[test]
fn half_hour_simulated_time() {
    for cycle in 0..120 {
        let mut cat = Engine::new(Settings {
            height: [0.035, 0.055, 0.085][cycle % 3],
            ..Default::default()
        });
        for _ in 0..END {
            cat.advance();
            let f = cat.frame();
            assert!(f.mass_center.is_finite() && f.rig.tail.iter().all(|p| p.is_finite()));
            assert!(f.contacts.into_iter().filter(|x| *x).count() >= 2);
        }
        assert!(cat.sit > 0.99);
    }
}
#[test]
fn memory_sweep() {
    for h in [0.035, 0.055, 0.085] {
        let s = qa::measure(Settings {
            height: h,
            ..Default::default()
        });
        assert_eq!(s.sill_overlap_ticks, [0; 4]);
        assert!(s.pause_straddles);
    }
}
#[test]
fn invalid_data_rejected() {
    assert!(!Settings {
        scale: f32::NAN,
        ..Default::default()
    }
    .valid());
    let mut cat = Engine::new(Default::default());
    cat.step(Intent {
        turn: f32::INFINITY,
        ..Default::default()
    });
    assert_eq!(cat.tick, 0);
}
