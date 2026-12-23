#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Unsur {
    Api,
    Es,
    Angin,
    Tanah,
    Petir,
    Air,
    Cahaya,
    Bayangan,
}

impl Unsur {
    pub const SEMUA: [Unsur; 8] =
        [Self::Api, Self::Es, Self::Angin, Self::Tanah, Self::Petir, Self::Air, Self::Cahaya, Self::Bayangan];

    /// Roda enam unsur; Cahaya dan Bayangan saling melukai.
    pub fn pengali(self, sasaran: Unsur) -> f32 {
        let (a, b) = (self as i32, sasaran as i32);
        if a >= 6 || b >= 6 {
            return if a >= 6 && b >= 6 && a != b { 1.5 } else { 1.0 };
        }
        match (b - a).rem_euclid(6) {
            1 => 1.5,
            5 => 0.67,
            _ => 1.0,
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn setiap_unsur_kuat_dan_lemah_terhadap_tepat_satu() {
        for a in Unsur::SEMUA {
            assert_eq!(Unsur::SEMUA.iter().filter(|b| a.pengali(**b) > 1.0).count(), 1, "{a:?}");
            assert_eq!(Unsur::SEMUA.iter().filter(|b| b.pengali(a) > 1.0).count(), 1, "{a:?}");
        }
    }
}
