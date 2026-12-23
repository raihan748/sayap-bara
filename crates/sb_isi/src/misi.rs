//! 42 misi utama, enam per pulau.
use sb_kontrak::isi::*;

pub static MISI: &[DataMisi] = &[DataMisi {
    pulau: 0,
    nama: "Sayap Pertama",
    ringkas: "Terbang ke dermaga.",
    buka: &[Ucap { siapa: Tokoh::Wulan, teks: "Langit kehilangan cahayanya." }],
    tujuan: &[Tujuan::Ke { di: (JenisTitik::Warga, 0), teks: "Terbang ke dermaga selatan" }],
    sela: &[],
    tutup: &[],
    hadiah: Hadiah { xp: 100, sisik: 50, inti: None, naga: None, pusaka: None },
}];
