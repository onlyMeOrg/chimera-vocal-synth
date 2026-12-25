//! Custo do motor sem áudio ou arquivos de entrada. Rode em release, com e sem `-- moving`.
use chimera::anatomy::human::ArticKey;
use chimera::control::score::{Gesture, Targets};
use chimera::engine::Engine;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let mut engine = Engine::new(48000.0);
    if std::env::args().nth(1).as_deref() == Some("moving") {
        let gestures: Vec<_> = (0..10)
            .map(|i| {
                let t = i as f64 * 0.1;
                let targets = Targets::default()
                    .with(ArticKey::Jaw, if i % 2 == 0 { 0.15 } else { 0.65 })
                    .with(ArticKey::LipAp, if i % 2 == 0 { 0.0 } else { 0.8 });
                Gesture::new(t, t + 0.1, 0.02, 0.03, 1.0, targets)
            })
            .collect();
        engine.schedule(&gestures, 0.0, true);
    }
    engine.set_gate(1.0);
    let mut out = [0.0f32; 48000];
    let start = Instant::now();
    for block in out.chunks_exact_mut(128) {
        engine.render(black_box(block));
    }
    let elapsed = start.elapsed().as_secs_f64() * 1000.0;
    assert!(out.iter().all(|x| x.is_finite()) && out.iter().any(|x| x.abs() > 0.01));
    if std::env::args().any(|s| s == "--bits") {
        let mut hex = String::with_capacity(out.len() * 8);
        for byte in out.iter().flat_map(|x| x.to_le_bytes()) {
            use std::fmt::Write;
            write!(hex, "{byte:02x}").unwrap();
        }
        println!("{hex}");
    } else {
        println!("{elapsed:.3}");
    }
}
