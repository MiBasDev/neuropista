//! Bench nativo: evoluciona sin dibujar y mide generaciones por segundo.
//!
//!     cargo run --release --example bench -- [generaciones] [poblacion]

use neuropista_sim::Sim;
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let gens: u32 = args.next().and_then(|a| a.parse().ok()).unwrap_or(200);
    let tam: usize = args.next().and_then(|a| a.parse().ok()).unwrap_or(60);

    let mut sim = Sim::nueva(1.0, 1, tam, 928.0, 520.0);
    let t0 = Instant::now();
    let mut ticks: u64 = 0;
    while sim.poblacion.generacion <= gens {
        sim.avanzar(1, 1.6);
        ticks += 1;
    }
    let s = t0.elapsed().as_secs_f64();
    println!(
        "{gens} generaciones · {tam} coches · {ticks} ticks en {s:.2} s → {:.1} gen/s, {:.0} ticks/s · récord {} checkpoints",
        gens as f64 / s,
        ticks as f64 / s,
        sim.poblacion.record
    );
}
