//! 37 pamungkas: 0..24 milik naga, 24..36 ganda, 36 Nagaraja.
use sb_kontrak::Unsur;
use sb_kontrak::isi::*;
use sb_kontrak::ulti::TipeUlti;

pub static ULTI: &[DataUlti] = &[DataUlti {
    nama: "Surya Runtuh",
    kalimat: "Matahari kedua lahir di langit lalu jatuh.",
    tipe: TipeUlti::Sinema,
    unsur: Unsur::Api,
    unsur2: None,
    babak: &[Babak { mulai: 0.0, lama: 3.0, pola: Pola::MatahariJatuh, jumlah: 1, jari: 60.0, porsi: 1.0, tingkat: 1 }],
}];
