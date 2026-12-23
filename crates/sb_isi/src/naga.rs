//! 24 naga, urutannya sama dengan tabel DESAIN_GAME bagian 3.5 (Bara nomor 0).
use sb_kontrak::isi::*;
use sb_kontrak::{SifatNaga, Unsur};

pub static NAGA: &[DataNaga] = &[DataNaga {
    nama: "Bara",
    unsur: Unsur::Api,
    tubuh: Tubuh::Klasik,
    peran: "Seimbang",
    kisah: "Naga pertama yang memilihmu.",
    sifat: SifatNaga::BARA,
    serang: 1.0,
    skala: 1.0,
    warna: [0xffffff, 0xffffff, 0xffb040],
    keahlian: Keahlian { nama: "Bola Bara", jenis: JenisKeahlian::Ledakan, jeda: 9.0, kuat: 1.0 },
    dapat: CaraDapat::Awal,
}];
