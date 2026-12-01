//! Red neuronal 5-6-2 con tanh. Los pesos van en un array plano de tamaño fijo:
//! [entrada→oculta (30) | sesgos ocultos (6) | oculta→salida (12) | sesgos salida (2)]

pub const NI: usize = 5;
pub const NH: usize = 6;
pub const NO: usize = 2;
pub const NPESOS: usize = NI * NH + NH + NH * NO + NO;

pub type Pesos = [f64; NPESOS];

/// Devuelve [giro, acelerador], ambos en (-1, 1). Sin reservas de memoria:
/// todo vive en la pila, que es lo que se ejecuta 60 coches × miles de ticks.
#[inline]
pub fn evaluar(pesos: &Pesos, entradas: &[f64; NI]) -> [f64; NO] {
    let mut h = [0.0; NH];
    let mut k = 0;
    for j in 0..NH {
        let mut s = 0.0;
        for e in entradas {
            s += e * pesos[k];
            k += 1;
        }
        h[j] = (s + pesos[NI * NH + j]).tanh();
    }

    let mut k = NI * NH + NH;
    let mut o = [0.0; NO];
    for j in 0..NO {
        let mut s = 0.0;
        for hi in &h {
            s += hi * pesos[k];
            k += 1;
        }
        o[j] = (s + pesos[NI * NH + NH + NH * NO + j]).tanh();
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cincuenta_pesos() {
        assert_eq!(NPESOS, 50);
    }

    #[test]
    fn pesos_a_cero_dan_salida_cero() {
        assert_eq!(evaluar(&[0.0; NPESOS], &[1.0; NI]), [0.0, 0.0]);
    }

    #[test]
    fn sesgo_de_salida_pasa_por_tanh() {
        let mut p = [0.0; NPESOS];
        p[NPESOS - 2] = 1.0;
        let o = evaluar(&p, &[0.0; NI]);
        assert!((o[0] - 1f64.tanh()).abs() < 1e-12);
    }
}
