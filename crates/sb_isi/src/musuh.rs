//! 14 musuh kecil, urutannya sama dengan `JenisMusuh`.
use sb_kontrak::isi::*;

pub static MUSUH: &[DataMusuh] =
    &[DataMusuh { jenis: JenisMusuh::Bayang, nama: "Bayang", petunjuk: "Kejar dari belakang.", nyawa: 60.0, serang: 6.0, laju: 26.0, jari: 3.0, xp: 12 }];
