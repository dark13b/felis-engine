use felis_core::*;
use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let base = Settings::default();
    let mut cat = Engine::new(base);
    match std::env::args().nth(1).as_deref() {
        Some("trace") | Some("model") => {
            let model = std::env::args().nth(1).unwrap() == "model";
            for tick in 0..=END {
                if tick > 0 {
                    cat.advance()
                }
                let f = cat.frame();
                if model {
                    if tick % 4 != 0 {
                        continue;
                    }
                    serde_json::to_writer(&mut out, &(tick, COLORS, f.parts()))?;
                } else {
                    serde_json::to_writer(&mut out, &f)?
                }
                writeln!(out)?;
            }
        }
        Some("bench") | None => {
            let mut times = Vec::new();
            for _ in 0..20 {
                cat = Engine::new(base);
                for _ in 0..END {
                    let now = std::time::Instant::now();
                    cat.advance();
                    std::hint::black_box(cat.frame());
                    times.push(now.elapsed().as_nanos() as u64);
                }
            }
            times.sort_unstable();
            let report = serde_json::json!({
                "experiment":"001","hz":HZ,"ticks":END,
                "step_plus_pose_samples":times.len(),"p95_ns":times[times.len()*95/100-1],
                "default":qa::measure(base),
                "memory_off":qa::measure(Settings{memory:false,..base}),
                "lock_off":qa::measure(Settings{lock:false,..base}),
                "low_sill":qa::measure(Settings{height:0.035,..base}),
                "high_sill":qa::measure(Settings{height:0.085,..base})
            });
            serde_json::to_writer_pretty(&mut out, &report)?;
            writeln!(out)?;
        }
        _ => {
            eprintln!("Usage: felis-cli [bench|trace|model]");
            std::process::exit(2)
        }
    }
    out.flush()
}
