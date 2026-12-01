//! Geometría del circuito: anillo deformado por senos, muros y raycasting.

pub const PUNTOS: usize = 64;
const ANCHO: f64 = 62.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct P {
    pub x: f64,
    pub y: f64,
}

/// Segmento de muro con su círculo envolvente precalculado (centro + radio),
/// para descartar de un plumazo los muros que ningún sensor puede alcanzar.
#[derive(Clone, Copy, Debug)]
pub struct Muro {
    pub a: P,
    pub b: P,
    pub centro: P,
    pub radio: f64,
}

pub struct Pista {
    pub ext: Vec<P>,
    pub int: Vec<P>,
    pub checkpoints: Vec<P>,
    pub muros: Vec<Muro>,
}

impl Pista {
    /// Misma fórmula que la versión JS: con la misma semilla sale el mismo circuito,
    /// así los campeones guardados en localStorage siguen valiendo.
    pub fn nueva(semilla: f64, w: f64, h: f64) -> Self {
        let (cx, cy) = (w / 2.0, h / 2.0);
        let r_base = w.min(h) * 0.42;
        let fase1 = semilla * 7.3;
        let fase2 = semilla * 3.1;
        let (rx, ry) = (1.28, 0.9); // achatar a lo ancho del canvas

        let mut ext = Vec::with_capacity(PUNTOS);
        let mut int = Vec::with_capacity(PUNTOS);
        let mut checkpoints = Vec::with_capacity(PUNTOS);
        for i in 0..PUNTOS {
            let a = i as f64 / PUNTOS as f64 * std::f64::consts::TAU;
            let r = r_base + (a * 3.0 + fase1).sin() * 34.0 + (a * 5.0 + fase2).cos() * 18.0;
            let (c, s) = (a.cos(), a.sin());
            ext.push(P {
                x: cx + c * (r + ANCHO / 2.0) * rx,
                y: cy + s * (r + ANCHO / 2.0) * ry,
            });
            int.push(P {
                x: cx + c * (r - ANCHO / 2.0) * rx,
                y: cy + s * (r - ANCHO / 2.0) * ry,
            });
            checkpoints.push(P {
                x: cx + c * r * rx,
                y: cy + s * r * ry,
            });
        }

        let mut muros = Vec::with_capacity(PUNTOS * 2);
        for anillo in [&ext, &int] {
            for i in 0..anillo.len() {
                let (a, b) = (anillo[i], anillo[(i + 1) % anillo.len()]);
                let centro = P {
                    x: (a.x + b.x) / 2.0,
                    y: (a.y + b.y) / 2.0,
                };
                let radio = (b.x - a.x).hypot(b.y - a.y) / 2.0;
                muros.push(Muro {
                    a,
                    b,
                    centro,
                    radio,
                });
            }
        }

        Pista {
            ext,
            int,
            checkpoints,
            muros,
        }
    }
}

/// Intersección rayo-segmento. El rayo sale de (px,py) con vector (dx,dy);
/// devuelve la fracción del rayo `u` hasta el choque, o `None`.
#[inline]
pub fn rayo_seg(px: f64, py: f64, dx: f64, dy: f64, a: P, b: P) -> Option<f64> {
    let (x1, y1, x2, y2) = (a.x, a.y, b.x, b.y);
    let den = (x1 - x2) * (-dy) - (y1 - y2) * (-dx);
    if den.abs() < 1e-9 {
        return None;
    }
    let t = ((x1 - px) * (-dy) - (y1 - py) * (-dx)) / den;
    let u = ((x1 - px) * (y1 - y2) - (y1 - py) * (x1 - x2)) / den;
    if (0.0..=1.0).contains(&t) && u > 0.0 {
        Some(u)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rayo_que_cruza_un_muro_vertical() {
        let u = rayo_seg(
            0.0,
            0.0,
            10.0,
            0.0,
            P { x: 5.0, y: -1.0 },
            P { x: 5.0, y: 1.0 },
        );
        assert!((u.unwrap() - 0.5).abs() < 1e-12);
    }

    #[test]
    fn rayo_paralelo_no_choca() {
        assert!(
            rayo_seg(
                0.0,
                0.0,
                10.0,
                0.0,
                P { x: 0.0, y: 1.0 },
                P { x: 5.0, y: 1.0 }
            )
            .is_none()
        );
    }

    #[test]
    fn pista_cerrada_con_128_muros() {
        let p = Pista::nueva(1.0, 928.0, 520.0);
        assert_eq!(p.muros.len(), PUNTOS * 2);
        assert_eq!(p.muros[PUNTOS - 1].b, p.ext[0]);
    }
}
