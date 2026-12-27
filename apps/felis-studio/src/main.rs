#![cfg_attr(windows, windows_subsystem = "windows")]
use bevy::{
    prelude::*,
    render::view::screenshot::{save_to_disk, Screenshot},
    window::WindowResolution,
};
use bevy_egui::{EguiContextPass, EguiContexts, EguiPlugin};
use felis_core::*;
mod panel;
#[derive(Component)]
struct Piece(usize);
#[derive(Component)]
struct Sill;
#[derive(Resource)]
struct Lab {
    cat: Engine,
    running: bool,
    manual: bool,
    elapsed: f32,
    rate: f32,
    angle: f32,
    elevation: f32,
    zoom: f32,
    bones: bool,
    skin: bool,
    pads: bool,
    ghost: bool,
    message: String,
    capture: Option<String>,
    frame: usize,
    track: Vec<[bool; 4]>,
    path: Vec<Vec3>,
    move_speed: f32,
    record: Option<std::io::BufWriter<std::fs::File>>,
}
impl Lab {
    fn seek(&mut self, tick: usize) {
        self.cat = replay(self.cat.settings, tick);
        self.elapsed = 0.;
        self.manual = false;
        self.path.clear();
    }
    fn track(&mut self) {
        let mut cat = Engine::new(self.cat.settings);
        self.track = (0..END)
            .map(|_| {
                cat.advance();
                cat.feet.map(|f| !f.swinging())
            })
            .collect();
    }
}
#[derive(Resource)]
struct Timing {
    file: String,
    durations: Vec<f64>,
}
fn profile(
    time: Res<Time<Real>>,
    lab: Res<Lab>,
    mut stats: ResMut<Timing>,
    mut exit: EventWriter<AppExit>,
) {
    if stats.file.is_empty() || lab.frame < 60 {
        return;
    }
    stats.durations.push(time.delta_secs_f64());
    if lab.cat.tick >= END {
        stats.durations.sort_by(f64::total_cmp);
        let n = stats.durations.len();
        let result = serde_json::json!({"frames":n,"average_fps":n as f64/stats.durations.iter().sum::<f64>(),
            "frame_p95_ms":stats.durations[n*95/100]*1000.,"warmup_frames":59});
        let saved = std::fs::File::create_new(&stats.file)
            .and_then(|f| serde_json::to_writer_pretty(f, &result).map_err(std::io::Error::other));
        exit.write(if saved.is_ok() {
            AppExit::Success
        } else {
            AppExit::error()
        });
    }
}
fn main() {
    let mut args = std::env::args().skip(1);
    let capture = if args.next().as_deref() == Some("--capture") {
        args.next()
    } else {
        None
    };
    let mut lab = Lab {
        cat: Engine::new(Settings::default()),
        manual: false,
        running: capture.is_none(),
        elapsed: 0.,
        rate: 1.,
        angle: 0.58,
        elevation: 0.28,
        zoom: 1.27,
        bones: false,
        skin: true,
        pads: true,
        ghost: false,
        message: String::new(),
        capture,
        frame: 0,
        track: vec![],
        path: vec![],
        move_speed: 0.44,
        record: None,
    };
    lab.track();
    let profile_file = std::env::args()
        .skip_while(|v| v != "--profile")
        .nth(1)
        .unwrap_or_default();
    let hd = !profile_file.is_empty() || std::env::args().any(|v| v == "--hd");
    let (w, h) = if std::env::args().any(|a| a == "--sequence") {
        (960., 540.)
    } else if hd {
        (1920., 1080.)
    } else {
        (1360., 800.)
    };
    App::new()
        .insert_resource(lab)
        .insert_resource(Timing {
            file: profile_file,
            durations: vec![],
        })
        .add_systems(Update, profile.after(simulate))
        .insert_resource(ClearColor(Color::srgb_u8(26, 36, 46)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Felis Studio   /   Locomotion laboratory".into(),
                resolution: WindowResolution::new(w, h).with_scale_factor_override(1.),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin {
            enable_multipass_for_primary_context: true,
        })
        .add_systems(Startup, setup)
        .add_systems(Update, (simulate, draw).chain())
        .add_systems(EguiContextPass, panel::controls)
        .run();
}
fn setup(
    mut cmd: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    lab: Res<Lab>,
) {
    let sphere = meshes.add(Sphere::new(1.).mesh().uv(28, 18));
    let cone = meshes.add(Cone::new(1., 2.).mesh().resolution(8));
    let paints = COLORS.map(|[r, g, b]| {
        materials.add(StandardMaterial {
            base_color: Color::srgb_u8(r, g, b),
            perceptual_roughness: 0.82,
            ..default()
        })
    });
    for (i, p) in lab.cat.frame().parts().iter().enumerate() {
        cmd.spawn((
            Piece(i),
            Mesh3d(if p.ear { cone.clone() } else { sphere.clone() }),
            MeshMaterial3d(paints[p.paint].clone()),
        ));
    }
    cmd.spawn((
        Mesh3d(meshes.add(Cuboid::new(200., 0.06, 200.))),
        MeshMaterial3d(materials.add(Color::srgb_u8(65, 82, 93))),
        Transform::from_xyz(0., -0.03, 0.),
    ));
    cmd.spawn((
        Sill,
        Mesh3d(meshes.add(Cuboid::new(1.1, 1., HALF_WIDTH * 2.))),
        MeshMaterial3d(materials.add(Color::srgb_u8(237, 167, 78))),
    ));
    cmd.insert_resource(AmbientLight {
        brightness: 410.,
        color: Color::srgb(0.88, 0.94, 1.),
        ..default()
    });
    cmd.spawn((
        DirectionalLight {
            illuminance: 9500.,
            shadows_enabled: true,
            shadow_depth_bias: 0.007,
            shadow_normal_bias: 0.25,
            ..default()
        },
        Transform::from_xyz(3., 5., 2.).looking_at(Vec3::ZERO, Vec3::Y),
        bevy::pbr::CascadeShadowConfigBuilder {
            first_cascade_far_bound: 1.8,
            maximum_distance: 12.,
            ..default()
        }
        .build(),
    ));
    cmd.spawn((
        DirectionalLight {
            illuminance: 4200.,
            color: Color::srgb(0.8, 0.91, 1.),
            ..default()
        },
        Transform::from_xyz(-1., 2., -3.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    cmd.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 0.69,
            near: 0.01,
            ..default()
        }),
        Transform::default(),
    ));
}

fn simulate(
    mut lab: ResMut<Lab>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut cmd: Commands,
    mut exit: EventWriter<AppExit>,
) {
    let l = &mut *lab;
    l.frame += 1;
    if let Some(folder) = l.capture.clone() {
        if std::env::args().any(|a| a == "--sequence") {
            if l.frame < 60 {
                l.seek(0);
            } else if l.frame <= 510 {
                let k = l.frame - 60;
                l.seek(k * 4);
                l.angle = 0.46 + 0.3 * (k as f32 * 0.022).cos();
                cmd.spawn(Screenshot::primary_window())
                    .observe(save_to_disk(format!("{folder}/{k:04}.png")));
            } else if l.frame > 555 {
                exit.write(AppExit::Success);
            }
            return;
        }
        let shots = [
            (422, 0.55, false, "walk"),
            (1230, 0.32, true, "memory"),
            (1455, 0., false, "cross"),
            (1800, 0.94, false, "sit"),
        ];
        let i = (l.frame - 1) / 45;
        if let Some(&(tick, angle, bones, name)) = shots.get(i) {
            if l.frame % 45 == 1 {
                l.seek(tick);
                l.angle = angle;
                l.bones = bones;
                l.skin = !bones;
            }
            if l.frame % 45 == 37 {
                cmd.spawn(Screenshot::primary_window())
                    .observe(save_to_disk(format!("{folder}/{name}.png")));
            }
        } else if l.frame > 230 {
            exit.write(AppExit::Success);
        }
        return;
    }
    if keys.just_pressed(KeyCode::Space) {
        l.running = !l.running
    }
    if keys.just_pressed(KeyCode::KeyR) {
        l.seek(0);
        l.running = true;
    }
    if keys.just_pressed(KeyCode::KeyB) {
        l.bones = !l.bones;
    }
    let key = |k| if keys.pressed(k) { 1.0 } else { 0.0 };
    let speed = key(KeyCode::KeyW) * l.move_speed;
    let turn = 1.8 * (key(KeyCode::KeyA) - key(KeyCode::KeyD));
    let sit = key(KeyCode::KeyS);
    if speed + turn.abs() + sit > 0. {
        l.manual = true;
        l.running = true;
        l.path.clear();
    }
    l.angle += (key(KeyCode::ArrowRight) - key(KeyCode::ArrowLeft)) * time.delta_secs() * 1.7;
    if !l.running {
        return;
    }
    l.elapsed += time.delta_secs().min(0.1) * l.rate;
    while l.elapsed >= DT {
        l.elapsed -= DT;
        if l.manual {
            let mut intent = Intent {
                speed,
                turn,
                look: 0.,
                sit,
            };
            if let Some(&target) = l.path.first() {
                let v = target - l.cat.root;
                let a = (-v.z).atan2(v.x) - l.cat.yaw;
                let delta = a.sin().atan2(a.cos());
                intent.turn = (delta * 6.).clamp(-1.8, 1.8);
                intent.speed = l.move_speed * delta.cos().max(0.) * smooth(v.length() / 0.12);
                if v.length() < 0.035 {
                    l.path.remove(0);
                }
            }
            l.cat.step(intent)
        } else if l.cat.tick < END {
            l.cat.advance()
        } else {
            l.running = false;
            break;
        }
        if let Some(w) = &mut l.record {
            use std::io::Write;
            if serde_json::to_writer(&mut *w, &l.cat.frame()).is_err()
                || w.write_all(b"\n").is_err()
            {
                l.message = "Recording write error".into();
                l.record = None;
            }
        }
    }
}
fn bones(g: &mut Gizmos, r: &Rig, c: Color) {
    for points in [
        &r.spine[..],
        &r.tail[..],
        &[r.shoulders, r.neck, r.head],
        &[r.pelvis, r.tail[0]],
    ] {
        g.linestrip(points.iter().copied(), c);
        for &p in points {
            g.sphere(p, 0.004, c);
        }
    }
    for (i, leg) in r.legs.iter().enumerate() {
        g.line(if i < 2 { r.shoulders } else { r.pelvis }, leg[0], c);
        g.linestrip(*leg, c);
        for &pt in leg {
            g.sphere(pt, 0.006, c);
        }
    }
    g.line(r.head, r.head + r.gaze * Vec3::X * 0.1, c);
}
fn draw(
    lab: Res<Lab>,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility)>,
    mut sill: Query<&mut Transform, (With<Sill>, Without<Piece>)>,
    mut cameras: Query<&mut Transform, (With<Camera3d>, Without<Sill>, Without<Piece>)>,
    mut g: Gizmos,
) {
    let l = &*lab;
    let frame = l.cat.frame();
    let parts = frame.parts();
    for (idx, mut tr, mut visible) in &mut pieces {
        let p = parts[idx.0];
        *tr = Transform {
            translation: p.center,
            rotation: p.rotation,
            scale: p.radii,
        };
        *visible = if l.skin {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    let h = l.cat.settings.height;
    for mut tr in &mut sill {
        tr.translation = Vec3::new(2., h / 2., SILL_Z);
        tr.scale.y = h.max(0.00001);
    }
    let angle = l.angle + frame.yaw;
    let side = Vec3::new(angle.sin(), 0., angle.cos());
    let right = Vec3::Y.cross(side);
    let target = frame.root + Vec3::Y * (0.156 * frame.rig.size) - right * 0.112 * l.zoom;
    for mut camera in &mut cameras {
        *camera = Transform::from_translation(
            target + (side * l.elevation.cos() + Vec3::Y * l.elevation.sin()) * l.zoom,
        )
        .looking_at(target, Vec3::Y);
    }
    let mint = Color::srgb_u8(99, 235, 199);
    let gold = Color::srgb_u8(255, 185, 81);
    let white = Color::srgb_u8(193, 231, 244);
    let ground = Vec3::Y * 0.001;
    for i in -30..=30 {
        let color = Color::srgba(0.56, 0.73, 0.8, if i % 5 == 0 { 0.34 } else { 0.11 });
        let x = i as f32 * 0.1;
        for (a, b) in [(Vec3::X, Vec3::Z), (Vec3::Z, Vec3::X)] {
            let o = ground + a * ((frame.root.dot(a)).round() + x) + b * frame.root.dot(b);
            g.line(o - b * 3., o + b * 3., color);
        }
    }
    if !l.path.is_empty() {
        g.linestrip(
            std::iter::once(frame.root + ground).chain(l.path.iter().map(|p| *p + ground)),
            gold,
        );
    }
    if l.bones || !l.skin {
        bones(&mut g, &frame.rig, mint);
        g.sphere(frame.mass_center, 0.013, gold);
        g.line(frame.mass_center, frame.mass_center.with_y(0.001), gold);
    }
    if l.ghost && !l.manual {
        let alt = replay(
            Settings {
                memory: false,
                ..l.cat.settings
            },
            frame.tick,
        )
        .frame();
        bones(&mut g, &alt.rig, gold);
    }
    if l.pads {
        for (i, p) in frame.paws.iter().enumerate() {
            let c = if frame.contacts[i] { mint } else { gold };
            g.circle(
                Isometry3d::new(*p + ground * 2., Quat::from_rotation_x(1.5707964)),
                0.036,
                c,
            );
            if !frame.contacts[i] {
                g.line(*p, p.with_y(0.), white);
            }
        }
    }
}
