//! All pointer inputs must be live, correctly aligned and exclusively owned
//! for the duration of each call. See bindings/c/felis.h.
#![allow(clippy::missing_safety_doc)]
use felis_core::*;
pub struct State {
    cat: Engine,
    input: Intent,
}
#[no_mangle]
pub extern "C" fn felis_create() -> *mut State {
    Box::into_raw(Box::new(State {
        cat: Engine::new(Settings::default()),
        input: Intent::default(),
    }))
}
#[no_mangle]
pub unsafe extern "C" fn felis_destroy(p: *mut State) {
    if !p.is_null() {
        drop(Box::from_raw(p))
    }
}
#[no_mangle]
pub unsafe extern "C" fn felis_load_rig(p: *mut State, scale: f32) -> bool {
    let Some(x) = p.as_mut() else { return false };
    let s = Settings {
        scale,
        ..x.cat.settings
    };
    if !s.valid() {
        return false;
    }
    x.cat = Engine::new(s);
    x.input = Intent::default();
    true
}
#[no_mangle]
pub unsafe extern "C" fn felis_load_profile(p: *mut State, stride: f32, lift: f32) -> bool {
    let Some(x) = p.as_mut() else { return false };
    let s = Settings {
        stride,
        lift,
        ..x.cat.settings
    };
    if !s.valid() {
        return false;
    }
    x.cat.settings = s;
    true
}
#[no_mangle]
pub unsafe extern "C" fn felis_set_environment(p: *mut State, height: f32, memory: bool) -> bool {
    let Some(x) = p.as_mut() else { return false };
    let s = Settings {
        height,
        memory,
        ..x.cat.settings
    };
    if !s.valid() {
        return false;
    }
    x.cat.settings = s;
    x.cat.seen = None;
    true
}
#[no_mangle]
pub unsafe extern "C" fn felis_set_intent(
    p: *mut State,
    speed: f32,
    turn: f32,
    look: f32,
    sit: f32,
) -> bool {
    let Some(x) = p.as_mut() else { return false };
    let input = Intent {
        speed,
        turn,
        look,
        sit,
    };
    if !input.valid() {
        return false;
    }
    x.input = input;
    true
}
#[no_mangle]
pub unsafe extern "C" fn felis_step(p: *mut State) -> bool {
    let Some(x) = p.as_mut() else { return false };
    x.cat.step(x.input);
    true
}
#[no_mangle]
pub unsafe extern "C" fn felis_advance_001(p: *mut State) -> bool {
    let Some(x) = p.as_mut() else { return false };
    if x.cat.tick >= END {
        return false;
    }
    x.cat.advance();
    true
}
#[no_mangle]
pub unsafe extern "C" fn felis_get_pose(p: *const State, out: *mut [f32; 120]) -> bool {
    let (Some(x), Some(dst)) = (p.as_ref(), out.as_mut()) else {
        return false;
    };
    let r = x.cat.rig();
    let points = [x.cat.root]
        .into_iter()
        .chain(r.spine)
        .chain([r.neck, r.head])
        .chain(r.legs.into_iter().flatten())
        .chain(r.tail);
    for (v, chunk) in points.zip(dst.chunks_exact_mut(3)) {
        chunk.copy_from_slice(&v.to_array())
    }
    true
}
#[no_mangle]
pub unsafe extern "C" fn felis_get_contacts(p: *const State, out: *mut [u8; 4]) -> bool {
    let (Some(x), Some(dst)) = (p.as_ref(), out.as_mut()) else {
        return false;
    };
    *dst = x.cat.frame().contacts.map(u8::from);
    true
}
#[no_mangle]
pub unsafe extern "C" fn felis_get_diagnostics(p: *const State, out: *mut [f32; 4]) -> bool {
    let (Some(x), Some(dst)) = (p.as_ref(), out.as_mut()) else {
        return false;
    };
    *dst = [
        x.cat.tick as f32,
        x.cat.yaw,
        x.cat.phase,
        x.cat.seen.unwrap_or(0.),
    ];
    true
}
