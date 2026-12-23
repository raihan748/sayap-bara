//! Derau gradien 2D dan turunannya (fbm, kikis, punggung).
use crate::acak::Acak;
use crate::hitung::jepit;

pub struct Derau {
    p: [u8; 512],
    gx: [f32; 256],
    gy: [f32; 256],
}

impl Derau {
    pub fn baru(benih: u32) -> Self {
        let mut r = Acak::baru(benih);
        let mut p: Vec<u8> = (0..=255).collect();
        for i in (1..256usize).rev() {
            let j = (r.f64() * (i as f64 + 1.0)) as usize;
            p.swap(i, j);
        }
        let mut d = Self { p: [0; 512], gx: [0.0; 256], gy: [0.0; 256] };
        for i in 0..512 {
            d.p[i] = p[i & 255];
        }
        for i in 0..256 {
            let a = r.f64() * std::f64::consts::TAU;
            d.gx[i] = (a.cos() * 1.5) as f32;
            d.gy[i] = (a.sin() * 1.5) as f32;
        }
        d
    }

    #[inline]
    fn sudut(&self, xi: i32, yi: i32) -> [usize; 4] {
        let (x, y) = ((xi & 255) as usize, (yi & 255) as usize);
        let (a, b) = (self.p[x] as usize, self.p[x + 1] as usize);
        [self.p[a + y] as usize, self.p[b + y] as usize, self.p[a + y + 1] as usize, self.p[b + y + 1] as usize]
    }

    /// Kira-kira -1..1.
    #[inline]
    pub fn d2(&self, x: f32, y: f32) -> f32 {
        let (fx0, fy0) = (x.floor(), y.floor());
        let (fx, fy) = (x - fx0, y - fy0);
        let [a, b, c, d] = self.sudut(fx0 as i32, fy0 as i32);
        let u = fx * fx * fx * (fx * (fx * 6.0 - 15.0) + 10.0);
        let v = fy * fy * fy * (fy * (fy * 6.0 - 15.0) + 10.0);
        let n0 = self.gx[a] * fx + self.gy[a] * fy;
        let n1 = self.gx[b] * (fx - 1.0) + self.gy[b] * fy;
        let n2 = self.gx[c] * fx + self.gy[c] * (fy - 1.0);
        let n3 = self.gx[d] * (fx - 1.0) + self.gy[d] * (fy - 1.0);
        n0 + (n1 - n0) * u + (n2 - n0) * v + (n0 - n1 - n2 + n3) * u * v
    }

    /// Derau beserta turunannya terhadap x dan y.
    #[inline]
    pub fn d2_turunan(&self, x: f32, y: f32) -> (f32, f32, f32) {
        let (fx0, fy0) = (x.floor(), y.floor());
        let (fx, fy) = (x - fx0, y - fy0);
        let [a, b, c, d] = self.sudut(fx0 as i32, fy0 as i32);
        let (gx, gy) = (&self.gx, &self.gy);
        let u = fx * fx * fx * (fx * (fx * 6.0 - 15.0) + 10.0);
        let v = fy * fy * fy * (fy * (fy * 6.0 - 15.0) + 10.0);
        let du = 30.0 * fx * fx * (fx * (fx - 2.0) + 1.0);
        let dv = 30.0 * fy * fy * (fy * (fy - 2.0) + 1.0);
        let va = gx[a] * fx + gy[a] * fy;
        let vb = gx[b] * (fx - 1.0) + gy[b] * fy;
        let vc = gx[c] * fx + gy[c] * (fy - 1.0);
        let vd = gx[d] * (fx - 1.0) + gy[d] * (fy - 1.0);
        let k = va - vb - vc + vd;
        let tx = gx[a] + u * (gx[b] - gx[a]) + v * (gx[c] - gx[a]) + u * v * (gx[a] - gx[b] - gx[c] + gx[d]) + du * (v * k + vb - va);
        let ty = gy[a] + u * (gy[b] - gy[a]) + v * (gy[c] - gy[a]) + u * v * (gy[a] - gy[b] - gy[c] + gy[d]) + dv * (u * k + vc - va);
        (va + u * (vb - va) + v * (vc - va) + u * v * k, tx, ty)
    }

    #[inline]
    fn putar(x: f32, y: f32) -> (f32, f32) {
        (x * 1.62 - y * 1.18, x * 1.18 + y * 1.62)
    }

    pub fn fbm(&self, mut x: f32, mut y: f32, oktaf: u32) -> f32 {
        let (mut s, mut a) = (0.0, 0.5);
        for _ in 0..oktaf {
            s += a * self.d2(x, y);
            (x, y) = Self::putar(x, y);
            a *= 0.5;
        }
        s
    }

    /// fbm yang terkikis: lereng curam menahan rincian, seperti gunung yang dierosi.
    pub fn kikis(&self, mut x: f32, mut y: f32, oktaf: u32) -> f32 {
        let (mut s, mut a, mut dx, mut dy) = (0.0, 0.5, 0.0, 0.0);
        for _ in 0..oktaf {
            let (n, tx, ty) = self.d2_turunan(x, y);
            dx += tx * a;
            dy += ty * a;
            s += a * n / (1.0 + 1.6 * (dx * dx + dy * dy));
            (x, y) = Self::putar(x, y);
            a *= 0.5;
        }
        s
    }

    /// Punggung bukit yang tajam, 0..1.
    pub fn punggung(&self, mut x: f32, mut y: f32, oktaf: u32) -> f32 {
        let (mut s, mut a, mut w) = (0.0, 0.5, 1.0);
        for _ in 0..oktaf {
            let mut n = 1.0 - self.d2(x, y).abs() * 1.35;
            n = n * n * w;
            w = jepit(n * 1.6, 0.0, 1.0);
            s += n * a;
            (x, y) = Self::putar(x, y);
            a *= 0.5;
        }
        s
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn terbatas_dan_sinambung() {
        let d = Derau::baru(7341);
        let mut lalu = d.d2(-50.0, 3.3);
        for i in 1..20_000 {
            let x = -50.0 + i as f32 * 0.005;
            let n = d.d2(x, 3.3);
            assert!(n.abs() <= 1.5, "{n}");
            assert!((n - lalu).abs() < 0.05);
            lalu = n;
        }
    }

    #[test]
    fn turunan_cocok_dengan_selisih() {
        let d = Derau::baru(7341);
        for i in 0..200 {
            let (x, y) = (i as f32 * 0.37 - 20.0, i as f32 * 0.21 + 4.0);
            let (n, tx, _) = d.d2_turunan(x, y);
            assert!((n - d.d2(x, y)).abs() < 1e-5);
            let e = 0.01;
            let beda = (d.d2(x + e, y) - d.d2(x - e, y)) / (2.0 * e);
            assert!((beda - tx).abs() < 0.05, "{beda} {tx}");
        }
    }
}
