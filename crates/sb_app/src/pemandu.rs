//! Petunjuk singkat di awal penerbangan. Tiap petunjuk hilang begitu pemain melakukannya.
use crate::kendali::Alat;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tanda {
    pub kemudi: bool,
    pub kepak: bool,
    pub tukik: bool,
    pub di_tanah: bool,
}

#[derive(Default)]
pub struct Pemandu {
    tahap: usize,
    lama: f32,
    jeda: f32,
}

const SELESAI: usize = 5;

impl Pemandu {
    pub fn langkah(&mut self, dt: f32, t: Tanda) {
        if self.tahap >= SELESAI {
            return;
        }
        let (lulus, perlu) = match self.tahap {
            0 => (t.kemudi, 0.8),
            1 => (t.kepak, 0.7),
            2 => (t.tukik, 0.7),
            3 => (t.di_tanah, 0.2),
            _ => (!t.di_tanah, 0.2),
        };
        if lulus {
            self.jeda += dt;
        }
        self.lama += dt;
        // mendarat itu pilihan: jangan menggantung di layar selamanya
        if self.jeda >= perlu || (self.tahap >= 3 && self.lama > 20.0) {
            *self = Self { tahap: if self.tahap == 3 && !t.di_tanah { SELESAI } else { self.tahap + 1 }, ..Default::default() };
        }
    }

    pub fn pesan(&self, alat: Alat) -> &'static str {
        let p = match alat {
            Alat::PapanKetik => ["Tekan W A S D untuk mengemudi", "Tahan Spasi untuk mengepak dan naik", "Tahan Shift untuk menukik dan melaju", "Tekan E untuk mendarat", "Tekan Spasi untuk lepas landas"],
            Alat::Sentuh => ["Geser jempol kiri untuk mengemudi", "Tahan Kepak untuk naik", "Tahan Tukik untuk melaju", "Ketuk Mendarat untuk turun ke tanah", "Ketuk Kepak untuk lepas landas"],
            Alat::Gamepad => ["Gerakkan stik kiri untuk mengemudi", "Tahan A untuk mengepak dan naik", "Tahan B untuk menukik dan melaju", "Tekan X untuk mendarat", "Tekan A untuk lepas landas"],
        };
        p.get(self.tahap).copied().unwrap_or("")
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn petunjuk_maju_hanya_setelah_dilakukan() {
        let mut p = Pemandu::default();
        let awal = p.pesan(Alat::Sentuh);
        for _ in 0..3000 {
            p.langkah(0.016, Tanda::default());
        }
        assert_eq!(p.pesan(Alat::Sentuh), awal);
        for t in [Tanda { kemudi: true, ..Default::default() }, Tanda { kepak: true, ..Default::default() }, Tanda { tukik: true, ..Default::default() }] {
            let lama = p.pesan(Alat::PapanKetik);
            for _ in 0..52 {
                p.langkah(0.016, t);
            }
            assert_ne!(p.pesan(Alat::PapanKetik), lama);
        }
        // tidak mendarat pun petunjuknya selesai
        for _ in 0..1400 {
            p.langkah(0.016, Tanda::default());
        }
        assert_eq!(p.pesan(Alat::PapanKetik), "");
    }
}
