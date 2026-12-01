//! Población, torneo, cruce uniforme, mutación y elitismo.

use crate::coche::Coche;
use crate::pista::Pista;
use crate::red::{NPESOS, Pesos};
use crate::rng::Rng;

pub const ELITE: usize = 4;
const TAM_TORNEO: usize = 3;
const AMPLITUD_MUTACION: f64 = 0.6;

/// Red de seguridad: si una generación se eterniza (un coche que avanza muy
/// despacio pero nunca llega a ocioso), se corta aquí.
pub const MAX_TICKS_GENERACION: u32 = 40_000;

#[derive(Clone, Copy, Debug, Default)]
pub struct PuntoHistorial {
    pub mejor: f32,
    pub media: f32,
}

pub struct Poblacion {
    pub coches: Vec<Coche>,
    pub generacion: u32,
    pub record: u32,
    pub mejor_gen: u32,
    pub tasa_mutacion: f64,
    pub historial: Vec<PuntoHistorial>,
    /// Mejor genoma visto en toda la sesión (el que JS guarda en localStorage).
    pub campeon: Option<(Pesos, u32, u32)>, // (pesos, fitness, generación)
    pub ticks_gen: u32,
    rng: Rng,
}

impl Poblacion {
    pub fn aleatoria(tam: usize, semilla_rng: u64, pista: &Pista) -> Self {
        let mut rng = Rng::new(semilla_rng);
        let coches = (0..tam)
            .map(|_| {
                let mut p = [0.0; NPESOS];
                p.iter_mut().for_each(|w| *w = rng.signo());
                Coche::new(p, pista)
            })
            .collect();
        Self::con(coches, rng)
    }

    /// Población sembrada con un campeón: una copia intacta + variaciones suaves.
    pub fn desde_campeon(tam: usize, pesos: &Pesos, semilla_rng: u64, pista: &Pista) -> Self {
        let mut rng = Rng::new(semilla_rng);
        let coches = (0..tam)
            .map(|i| {
                let mut p = *pesos;
                if i > 0 {
                    for w in p.iter_mut() {
                        if rng.unidad() < 0.05 {
                            *w += rng.signo() * 0.3;
                        }
                    }
                }
                Coche::new(p, pista)
            })
            .collect();
        Self::con(coches, rng)
    }

    fn con(coches: Vec<Coche>, rng: Rng) -> Self {
        Poblacion {
            coches,
            generacion: 1,
            record: 0,
            mejor_gen: 0,
            tasa_mutacion: 0.08,
            historial: Vec::new(),
            campeon: None,
            ticks_gen: 0,
            rng,
        }
    }

    pub fn vivos(&self) -> usize {
        self.coches.iter().filter(|c| c.vivo()).count()
    }

    /// Índice del coche con más fitness (el primero en caso de empate, como en JS).
    pub fn lider(&self) -> usize {
        let mut l = 0;
        for (i, c) in self.coches.iter().enumerate() {
            if c.fitness > self.coches[l].fitness {
                l = i;
            }
        }
        l
    }

    /// Avanza un tick. Devuelve `true` si con él ha terminado la generación.
    pub fn tick(&mut self, dt: f64, pista: &Pista) -> bool {
        let mut vivos = 0;
        for c in self.coches.iter_mut() {
            c.paso(dt, pista);
            if c.vivo() {
                vivos += 1;
            }
        }
        self.ticks_gen += 1;
        if vivos == 0 || self.ticks_gen >= MAX_TICKS_GENERACION {
            self.siguiente_generacion(pista);
            return true;
        }
        false
    }

    fn torneo(&mut self) -> usize {
        let n = self.coches.len();
        let mut mejor = self.rng.indice(n);
        for _ in 1..TAM_TORNEO {
            let rival = self.rng.indice(n);
            if self.coches[rival].fitness > self.coches[mejor].fitness {
                mejor = rival;
            }
        }
        mejor
    }

    pub fn siguiente_generacion(&mut self, pista: &Pista) {
        // sort_by_key es estable, igual que Array.prototype.sort
        self.coches.sort_by_key(|c| std::cmp::Reverse(c.fitness));
        self.mejor_gen = self.coches[0].fitness;
        self.record = self.record.max(self.mejor_gen);
        let media =
            self.coches.iter().map(|c| c.fitness as f64).sum::<f64>() / self.coches.len() as f64;
        self.historial.push(PuntoHistorial {
            mejor: self.mejor_gen as f32,
            media: media as f32,
        });

        let mejor = &self.coches[0];
        if self.campeon.is_none_or(|(_, f, _)| mejor.fitness > f) {
            self.campeon = Some((mejor.pesos, mejor.fitness, self.generacion));
        }

        let tam = self.coches.len();
        let mut nuevos: Vec<Coche> = Vec::with_capacity(tam);
        // elitismo: los mejores pasan intactos
        for e in self.coches.iter().take(ELITE.min(tam)) {
            nuevos.push(Coche::new(e.pesos, pista));
        }
        while nuevos.len() < tam {
            let (pa, ma) = (self.torneo(), self.torneo());
            let mut hijo = [0.0; NPESOS];
            for (i, w) in hijo.iter_mut().enumerate() {
                *w = if self.rng.unidad() < 0.5 {
                    self.coches[pa].pesos[i]
                } else {
                    self.coches[ma].pesos[i]
                };
            }
            for w in hijo.iter_mut() {
                if self.rng.unidad() < self.tasa_mutacion {
                    *w += self.rng.signo() * AMPLITUD_MUTACION;
                }
            }
            nuevos.push(Coche::new(hijo, pista));
        }
        self.coches = nuevos;
        self.generacion += 1;
        self.ticks_gen = 0;
    }
}
