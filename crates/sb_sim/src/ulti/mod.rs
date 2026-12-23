//! Memainkan jurus pamungkas dari `sb_isi::ULTI`.
use sb_kontrak::ulti::{KonteksUlti, Pamungkas, StatusUlti, TipeUlti};

struct Kosong;
impl Pamungkas for Kosong {
    fn tipe(&self) -> TipeUlti {
        TipeUlti::Sinema
    }
    fn langkah(&mut self, _dt: f32, _k: &mut KonteksUlti) -> StatusUlti {
        StatusUlti::Selesai
    }
}

/// `tingkat` kebangkitan 1..3. `pertama` memutar versi panjang.
pub fn mulai(id: u8, tingkat: u8, pertama: bool) -> Box<dyn Pamungkas> {
    let _ = (id, tingkat, pertama);
    Box::new(Kosong)
}

/// Nomor jurus ganda untuk pasangan unsur ini.
pub fn ganda(a: sb_kontrak::Unsur, b: sb_kontrak::Unsur) -> Option<u8> {
    let _ = (a, b);
    None
}
