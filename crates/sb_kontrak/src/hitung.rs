//! Rumus kecil yang dipakai di mana-mana.
use std::f32::consts::{PI, TAU};

#[inline]
pub fn jepit(v: f32, a: f32, b: f32) -> f32 {
    if v < a { a } else if v > b { b } else { v }
}

#[inline]
pub fn campur(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Peralihan halus 0..1. Boleh dipanggil terbalik (a lebih besar dari b).
#[inline]
pub fn halus(a: f32, b: f32, x: f32) -> f32 {
    let t = jepit((x - a) / (b - a), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Mendekati sasaran dengan kecepatan yang tidak bergantung pada FPS.
#[inline]
pub fn redam(a: f32, b: f32, k: f32, dt: f32) -> f32 {
    a + (b - a) * (1.0 - (-k * dt).exp())
}

/// Selisih sudut terpendek dari a ke b.
#[inline]
pub fn beda_sudut(a: f32, b: f32) -> f32 {
    let mut d = (b - a) % TAU;
    if d > PI {
        d -= TAU;
    }
    if d < -PI {
        d += TAU;
    }
    d
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn halus_boleh_terbalik() {
        assert!((halus(1.0, 0.8, 0.9) - 0.5).abs() < 1e-5);
        assert_eq!(halus(1.0, 0.8, 1.2), 0.0);
        assert_eq!(halus(1.0, 0.8, 0.5), 1.0);
    }

    #[test]
    fn beda_sudut_memilih_jalan_pendek() {
        assert!((beda_sudut(3.0, -3.0) - (TAU - 6.0)).abs() < 1e-5);
        assert!((beda_sudut(0.2, 0.5) - 0.3).abs() < 1e-6);
    }

    #[test]
    fn redam_tidak_tergantung_fps() {
        let sekali = redam(0.0, 1.0, 4.0, 0.1);
        let mut pecah = 0.0;
        for _ in 0..10 {
            pecah = redam(pecah, 1.0, 4.0, 0.01);
        }
        assert!((sekali - pecah).abs() < 1e-5);
    }
}
