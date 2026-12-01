//! NeuroPista · motor de simulación en Rust → WebAssembly.
//!
//! Interfaz deliberadamente plana: funciones `extern "C"` con números y punteros a
//! la memoria lineal. El JS crea `Float32Array`/`Float64Array` sobre
//! `memory.buffer` en cada frame (no se cachean: si la memoria crece, las vistas
//! viejas se quedan separadas). Sin wasm-bindgen ni glue generado.
//!
//! Todo el estado vive en un `thread_local` (wasm32 es monohilo).

pub mod coche;
pub mod evolucion;
pub mod pista;
pub mod red;
pub mod rng;

use std::cell::RefCell;

use coche::{ALCANCE, ANGULOS_SENSOR, MAX_VUELTAS};
use evolucion::{ELITE, Poblacion};
use pista::{PUNTOS, Pista};
use red::{NPESOS, Pesos};

/// Floats por coche en el buffer exportado: x, y, ang, estado, fitness, 5 sensores.
pub const STRIDE_COCHE: usize = 10;

pub struct Sim {
    pub pista: Pista,
    pub poblacion: Poblacion,
    pub semilla_pista: f64,
    ancho: f64,
    alto: f64,
    buf_coches: Vec<f32>,
    buf_pista: Vec<f32>,
    buf_historial: Vec<f32>,
    buf_campeon: Vec<f64>,
}

impl Sim {
    pub fn nueva(semilla_pista: f64, semilla_rng: u64, tam: usize, ancho: f64, alto: f64) -> Self {
        let pista = Pista::nueva(semilla_pista, ancho, alto);
        let poblacion = Poblacion::aleatoria(tam, semilla_rng, &pista);
        let mut s = Sim {
            pista,
            poblacion,
            semilla_pista,
            ancho,
            alto,
            buf_coches: Vec::new(),
            buf_pista: Vec::new(),
            buf_historial: Vec::new(),
            buf_campeon: vec![0.0; NPESOS],
        };
        s.exportar_pista();
        s.exportar_coches();
        s
    }

    /// Avanza `pasos` ticks y devuelve cuántas generaciones se han cerrado.
    pub fn avanzar(&mut self, pasos: u32, dt: f64) -> u32 {
        let mut cerradas = 0;
        for _ in 0..pasos {
            if self.poblacion.tick(dt, &self.pista) {
                cerradas += 1;
            }
        }
        cerradas
    }

    fn exportar_pista(&mut self) {
        self.buf_pista.clear();
        for anillo in [&self.pista.ext, &self.pista.int, &self.pista.checkpoints] {
            for p in anillo {
                self.buf_pista.extend_from_slice(&[p.x as f32, p.y as f32]);
            }
        }
    }

    fn exportar_coches(&mut self) {
        self.buf_coches.clear();
        for c in &self.poblacion.coches {
            self.buf_coches.extend_from_slice(&[
                c.x as f32,
                c.y as f32,
                c.ang as f32,
                c.estado as u8 as f32,
                c.fitness as f32,
            ]);
            self.buf_coches.extend(c.sensores.iter().map(|&s| s as f32));
        }
    }

    fn exportar_historial(&mut self) {
        self.buf_historial.clear();
        for h in &self.poblacion.historial {
            self.buf_historial.extend_from_slice(&[h.mejor, h.media]);
        }
    }
}

thread_local! {
    static SIM: RefCell<Option<Sim>> = const { RefCell::new(None) };
    /// Buffer de entrada para que JS escriba los pesos de un campeón guardado.
    static ENTRADA: RefCell<[f64; NPESOS]> = const { RefCell::new([0.0; NPESOS]) };
    static CONSTANTES: [f32; 10] = const { [
        ALCANCE as f32,
        ANGULOS_SENSOR[0] as f32, ANGULOS_SENSOR[1] as f32, ANGULOS_SENSOR[2] as f32,
        ANGULOS_SENSOR[3] as f32, ANGULOS_SENSOR[4] as f32,
        PUNTOS as f32, NPESOS as f32, ELITE as f32, MAX_VUELTAS as f32,
    ] };
}

/// Acceso al estado. Antes de `iniciar()` devuelve el valor por defecto
/// en vez de hacer panic (que en wasm es un `unreachable` opaco).
fn con<R: Default>(f: impl FnOnce(&mut Sim) -> R) -> R {
    SIM.with(|s| s.borrow_mut().as_mut().map(f).unwrap_or_default())
}

fn semilla_u64(x: f64) -> u64 {
    x.to_bits() ^ 0xA076_1D64_78BD_642F
}

// ---------------------------------------------------------------- API wasm

#[unsafe(no_mangle)]
pub extern "C" fn iniciar(semilla_pista: f64, semilla_rng: f64, tam: u32, ancho: f64, alto: f64) {
    let sim = Sim::nueva(
        semilla_pista,
        semilla_u64(semilla_rng),
        tam.max(ELITE as u32 + 2) as usize,
        ancho,
        alto,
    );
    SIM.with(|s| *s.borrow_mut() = Some(sim));
}

/// Avanza `pasos` ticks; devuelve las generaciones cerradas por el camino.
#[unsafe(no_mangle)]
pub extern "C" fn avanzar(pasos: u32, dt: f64) -> u32 {
    con(|s| {
        let n = s.avanzar(pasos, dt);
        s.exportar_coches();
        if n > 0 {
            s.exportar_historial();
        }
        n
    })
}

/// Reconstruye la pista con `semilla_pista` y siembra la población con los pesos
/// que JS haya escrito en `entrada_ptr()`.
#[unsafe(no_mangle)]
pub extern "C" fn sembrar_campeon(semilla_pista: f64, semilla_rng: f64) {
    let pesos: Pesos = ENTRADA.with(|e| *e.borrow());
    con(|s| {
        let tam = s.poblacion.coches.len();
        let tasa = s.poblacion.tasa_mutacion;
        s.pista = Pista::nueva(semilla_pista, s.ancho, s.alto);
        s.semilla_pista = semilla_pista;
        s.poblacion = Poblacion::desde_campeon(tam, &pesos, semilla_u64(semilla_rng), &s.pista);
        s.poblacion.tasa_mutacion = tasa;
        s.exportar_pista();
        s.exportar_coches();
        s.exportar_historial();
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn set_mutacion(tasa: f64) {
    con(|s| s.poblacion.tasa_mutacion = tasa.clamp(0.0, 1.0));
}

#[unsafe(no_mangle)]
pub extern "C" fn generacion() -> u32 {
    con(|s| s.poblacion.generacion)
}
#[unsafe(no_mangle)]
pub extern "C" fn vivos() -> u32 {
    con(|s| s.poblacion.vivos() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn record() -> u32 {
    con(|s| s.poblacion.record)
}
#[unsafe(no_mangle)]
pub extern "C" fn mejor_generacion() -> u32 {
    con(|s| s.poblacion.mejor_gen)
}
#[unsafe(no_mangle)]
pub extern "C" fn lider() -> u32 {
    con(|s| s.poblacion.lider() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn num_coches() -> u32 {
    con(|s| s.poblacion.coches.len() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn semilla_pista() -> f64 {
    con(|s| s.semilla_pista)
}

#[unsafe(no_mangle)]
pub extern "C" fn coches_ptr() -> *const f32 {
    con(|s| s.buf_coches.as_ptr() as usize) as *const f32
}
#[unsafe(no_mangle)]
pub extern "C" fn stride_coche() -> u32 {
    STRIDE_COCHE as u32
}
/// ext (PUNTOS×2) | int (PUNTOS×2) | checkpoints (PUNTOS×2)
#[unsafe(no_mangle)]
pub extern "C" fn pista_ptr() -> *const f32 {
    con(|s| s.buf_pista.as_ptr() as usize) as *const f32
}
/// Pares (mejor, media) por generación.
#[unsafe(no_mangle)]
pub extern "C" fn historial_ptr() -> *const f32 {
    con(|s| s.buf_historial.as_ptr() as usize) as *const f32
}
#[unsafe(no_mangle)]
pub extern "C" fn historial_len() -> u32 {
    con(|s| s.poblacion.historial.len() as u32)
}

/// Pesos del mejor genoma de la sesión (NPESOS f64). Llamar antes a `campeon_fitness()`.
#[unsafe(no_mangle)]
pub extern "C" fn campeon_ptr() -> *const f64 {
    con(|s| {
        if let Some((p, _, _)) = s.poblacion.campeon {
            s.buf_campeon.copy_from_slice(&p);
        }
        s.buf_campeon.as_ptr() as usize
    }) as *const f64
}
/// -1 si todavía no hay campeón.
#[unsafe(no_mangle)]
pub extern "C" fn campeon_fitness() -> i32 {
    SIM.with(|s| {
        s.borrow()
            .as_ref()
            .and_then(|s| s.poblacion.campeon)
            .map_or(-1, |(_, f, _)| f as i32)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn campeon_generacion() -> u32 {
    con(|s| s.poblacion.campeon.map_or(0, |(_, _, g)| g))
}

#[unsafe(no_mangle)]
pub extern "C" fn entrada_ptr() -> *mut f64 {
    ENTRADA.with(|e| e.as_ptr() as *mut f64)
}

/// [ALCANCE, 5 ángulos de sensor, PUNTOS, NPESOS, ELITE, MAX_VUELTAS]
#[unsafe(no_mangle)]
pub extern "C" fn constantes_ptr() -> *const f32 {
    CONSTANTES.with(|c| c.as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pista::rayo_seg;

    #[test]
    fn el_descarte_de_muros_no_cambia_los_sensores() {
        let mut sim = Sim::nueva(1.0, 42, 60, 928.0, 520.0);
        for _ in 0..3000 {
            sim.avanzar(1, 1.6);
            for c in sim.poblacion.coches.iter().filter(|c| c.vivo()) {
                for (s, &ang) in ANGULOS_SENSOR.iter().enumerate() {
                    // sensores leídos al principio del tick, antes de mover el coche:
                    // recomputamos sobre una copia en su posición actual
                    let mut copia = c.clone();
                    copia.leer_sensores(&sim.pista);
                    let a = c.ang + ang;
                    let (dx, dy) = (a.cos() * ALCANCE, a.sin() * ALCANCE);
                    let bruto = sim
                        .pista
                        .muros
                        .iter()
                        .filter_map(|m| rayo_seg(c.x, c.y, dx, dy, m.a, m.b))
                        .fold(1.0f64, f64::min);
                    assert_eq!(copia.sensores[s], bruto);
                }
            }
        }
    }

    #[test]
    fn misma_semilla_misma_evolucion() {
        let mut a = Sim::nueva(1.0, 7, 60, 928.0, 520.0);
        let mut b = Sim::nueva(1.0, 7, 60, 928.0, 520.0);
        a.avanzar(20_000, 1.6);
        b.avanzar(20_000, 1.6);
        assert_eq!(a.poblacion.generacion, b.poblacion.generacion);
        assert_eq!(a.poblacion.record, b.poblacion.record);
    }

    #[test]
    fn evoluciona_hasta_completar_vueltas() {
        // con 60 coches y la pista por defecto, en 80 generaciones alguno da la vuelta
        let mut sim = Sim::nueva(1.0, 1, 60, 928.0, 520.0);
        while sim.poblacion.generacion <= 80 {
            sim.avanzar(1000, 1.6);
        }
        assert!(
            sim.poblacion.record >= PUNTOS as u32,
            "récord {}",
            sim.poblacion.record
        );
    }

    #[test]
    fn campeon_se_resiembra() {
        let mut sim = Sim::nueva(1.0, 3, 60, 928.0, 520.0);
        while sim.poblacion.generacion < 5 {
            sim.avanzar(500, 1.6);
        }
        let (p, _, _) = sim.poblacion.campeon.unwrap();
        let pob = Poblacion::desde_campeon(60, &p, 9, &sim.pista);
        assert_eq!(pob.coches[0].pesos, p);
    }
}
