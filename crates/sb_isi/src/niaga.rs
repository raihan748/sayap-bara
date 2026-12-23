//! Pusaka, bangunan desa, dan kartu cerita penjelajahan kandang.
use sb_kontrak::isi::*;

pub static PUSAKA: &[DataPusaka] =
    &[DataPusaka { nama: "Sisik Embun", kalimat: "Menukik membekukan musuh di dekatmu.", efek: EfekPusaka::TukikMembekukan, harga: 200 }];

/// Kandang, pandai pusaka, dapur, menara angin, balai gamelan, kebun, perpustakaan lontar, altar.
pub static BANGUNAN: &[DataBangunan] =
    &[DataBangunan { nama: "Kandang", manfaat: ["Jelajah 1 naga", "Jelajah 2 naga", "Jelajah 3 naga"], harga: [100, 300, 800] }];

/// Judul dan isi singkat.
pub static KARTU: &[(&str, &str)] = &[("Bulu di Pematang", "Naga pulang membawa sehelai bulu.")];
