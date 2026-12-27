use felis_core::{Engine, Intent, Settings};
fn main() {
    let mut cat = Engine::new(Settings::default());
    for _ in 0..120 {
        cat.step(Intent {
            speed: 0.3,
            ..Default::default()
        });
    }
    println!("{:?}", cat.frame().paws);
}
