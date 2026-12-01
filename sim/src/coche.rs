//! Física, sensores y fitness de cada coche.

use crate::pista::{PUNTOS, Pista, rayo_seg};
use crate::red::{NI, Pesos, evaluar};

pub const ANGULOS_SENSOR: [f64; NI] = [
    -std::f64::consts::PI / 2.2,
    -std::f64::consts::PI / 4.4,
    0.0,
    std::f64::consts::PI / 4.4,
    std::f64::consts::PI / 2.2,
];
pub const ALCANCE: f64 = 130.0;

/// Un coche que completa estas vueltas se retira: ya ha demostrado lo que tenía que
/// demostrar. En la versión JS un coche perfecto no moría nunca y la generación no
/// terminaba; con el modo turbo sin dibujo eso bloquearía la evolución.
pub const MAX_VUELTAS: u32 = 3;

const RADIO_CHECKPOINT: f64 = 46.0;
const DISTANCIA_CHOQUE: f64 = 7.0;
const MAX_OCIOSO: f64 = 260.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Estado {
    Muerto = 0,
    Vivo = 1,
    /// Ha completado MAX_VUELTAS.
    Meta = 2,
}

#[derive(Clone)]
pub struct Coche {
    pub pesos: Pesos,
    pub x: f64,
    pub y: f64,
    pub ang: f64,
    pub v: f64,
    pub estado: Estado,
    pub fitness: u32,
    pub cp: usize,
    pub vueltas: u32,
    pub ocioso: f64,
    pub sensores: [f64; NI],
}

impl Coche {
    pub fn new(pesos: Pesos, pista: &Pista) -> Self {
        let mut c = Coche {
            pesos,
            x: 0.0,
            y: 0.0,
            ang: 0.0,
            v: 0.0,
            estado: Estado::Vivo,
            fitness: 0,
            cp: 1,
            vueltas: 0,
            ocioso: 0.0,
            sensores: [0.0; NI],
        };
        c.reset(pista);
        c
    }

    pub fn reset(&mut self, pista: &Pista) {
        let (p0, p1) = (pista.checkpoints[0], pista.checkpoints[1]);
        self.x = p0.x;
        self.y = p0.y;
        self.ang = (p1.y - p0.y).atan2(p1.x - p0.x);
        self.v = 0.0;
        self.estado = Estado::Vivo;
        self.fitness = 0;
        self.cp = 1;
        self.vueltas = 0;
        self.ocioso = 0.0;
        self.sensores = [0.0; NI];
    }

    #[inline]
    pub fn vivo(&self) -> bool {
        self.estado == Estado::Vivo
    }

    /// 5 rayos contra los muros. 0 = pegado al muro, 1 = libre.
    ///
    /// Antes de lanzar rayos se descartan los muros cuyo círculo envolvente queda
    /// fuera del alcance: de 128 segmentos suelen quedar unos 10. El resultado es
    /// idéntico (un choque exige un punto del muro a ≤ ALCANCE), solo que más barato.
    pub fn leer_sensores(&mut self, pista: &Pista) {
        let mut cerca = [0u8; 2 * PUNTOS];
        let mut n = 0;
        for (i, m) in pista.muros.iter().enumerate() {
            let lim = ALCANCE + m.radio;
            let (dx, dy) = (m.centro.x - self.x, m.centro.y - self.y);
            if dx * dx + dy * dy <= lim * lim {
                cerca[n] = i as u8;
                n += 1;
            }
        }

        for (s, &angulo) in ANGULOS_SENSOR.iter().enumerate() {
            let a = self.ang + angulo;
            let (dx, dy) = (a.cos() * ALCANCE, a.sin() * ALCANCE);
            let mut min = 1.0f64;
            for &i in &cerca[..n] {
                let m = &pista.muros[i as usize];
                if let Some(u) = rayo_seg(self.x, self.y, dx, dy, m.a, m.b)
                    && u < min
                {
                    min = u;
                }
            }
            self.sensores[s] = min;
        }
    }

    pub fn paso(&mut self, dt: f64, pista: &Pista) {
        if !self.vivo() {
            return;
        }
        self.leer_sensores(pista);
        let [giro, acel] = evaluar(&self.pesos, &self.sensores);
        self.ang += giro * 0.065 * dt;
        self.v += (acel * 0.5 + 0.55) * 0.14 * dt; // sesgo a avanzar
        self.v *= 0.965;
        self.x += self.ang.cos() * self.v * dt;
        self.y += self.ang.sin() * self.v * dt;

        // choque: algún sensor casi a cero
        let min = self.sensores.iter().copied().fold(f64::INFINITY, f64::min);
        if min * ALCANCE < DISTANCIA_CHOQUE {
            self.estado = Estado::Muerto;
            return;
        }

        // progreso por checkpoints
        let obj = pista.checkpoints[self.cp % PUNTOS];
        if (obj.x - self.x).hypot(obj.y - self.y) < RADIO_CHECKPOINT {
            self.cp += 1;
            self.fitness += 1;
            self.ocioso = 0.0;
            if self.cp.is_multiple_of(PUNTOS) {
                self.vueltas += 1;
                if self.vueltas >= MAX_VUELTAS {
                    self.estado = Estado::Meta;
                }
            }
        } else {
            self.ocioso += dt;
            if self.ocioso > MAX_OCIOSO {
                self.estado = Estado::Muerto; // se ha quedado dando vueltas
            }
        }
    }
}
