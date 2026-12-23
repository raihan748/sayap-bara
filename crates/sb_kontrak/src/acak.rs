//! Acak berbenih. Urutannya sama dengan referensi supaya dunia bisa diulang.

#[derive(Clone, Debug)]
pub struct Acak(u32);

impl Acak {
    pub fn baru(benih: u32) -> Self {
        Self(benih)
    }

    /// Angka 0..1 (mulberry32).
    pub fn f(&mut self) -> f32 {
        self.f64() as f32
    }

    pub fn f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }

    pub fn antara(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// Angka 0..1 yang tetap untuk satu petak.
#[inline]
pub fn hash2(x: i32, y: i32) -> f32 {
    let mut h = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263));
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1_274_126_177);
    ((h ^ ((h as u32) >> 16) as i32) as u32) as f32 / 4_294_967_296.0
}

#[cfg(test)]
mod uji {
    use super::*;

    /// Angka pembanding dihasilkan `G.rng(7341)` dan `G.hash2` di Node.
    #[test]
    fn sama_dengan_referensi() {
        let mut a = Acak::baru(7341);
        for harap in RNG_7341 {
            assert!((a.f64() - harap).abs() < 1e-12);
        }
        assert!((hash2(12, -7) - HASH_12_M7).abs() < 1e-6);
        assert!((hash2(-300, 451) - HASH_M300_451).abs() < 1e-6);
    }

    include!("acak_acuan.rs");
}
