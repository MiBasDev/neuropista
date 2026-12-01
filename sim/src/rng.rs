//! Generador pseudoaleatorio SplitMix64.
//!
//! En wasm32-unknown-unknown no hay `Math.random()`, así que la semilla llega
//! desde JS. Ventaja de paso: con la misma semilla la evolución es
//! reproducible, cosa que la versión JS no podía garantizar.

pub struct Rng(u64);

impl Rng {
    pub fn new(semilla: u64) -> Self {
        Rng(semilla)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniforme en [0, 1).
    pub fn unidad(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// Uniforme en [-1, 1).
    pub fn signo(&mut self) -> f64 {
        self.unidad() * 2.0 - 1.0
    }

    /// Índice uniforme en [0, n).
    pub fn indice(&mut self, n: usize) -> usize {
        ((self.unidad() * n as f64) as usize).min(n - 1)
    }
}
