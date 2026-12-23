/// Kemauan pemain dalam satu langkah, dari alat apa pun.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Masukan {
    /// Kanan positif, -1..1.
    pub x: f32,
    /// Naik positif, -1..1.
    pub y: f32,
    /// Geseran pandangan sejak langkah terakhir, dalam radian.
    pub lihat_x: f32,
    pub lihat_y: f32,
    pub kepak: bool,
    pub tukik: bool,
    pub sembur: bool,
    pub rem: bool,
    pub belakang: bool,
}

impl Masukan {
    /// Buang nilai rusak supaya tidak pernah masuk ke simulasi.
    pub fn bersih(mut self) -> Self {
        for v in [&mut self.x, &mut self.y] {
            *v = if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 };
        }
        for v in [&mut self.lihat_x, &mut self.lihat_y] {
            *v = if v.is_finite() { v.clamp(-3.2, 3.2) } else { 0.0 };
        }
        self
    }
}
