//! Harga, syarat, dan tugas harian. Satu tempat untuk simulasi dan menu, supaya yang tertulis selalu sama dengan yang terjadi.
use sb_kontrak::Acak;
use sb_kontrak::isi::DataPusaka;

pub const HARGA_MAKAN: u32 = 40;
pub const BATAS_LATIH: u8 = 5;
pub const PILIHAN_JAM: [u8; 4] = [2, 4, 8, 12];

/// Level, Sisik, dan Inti Unsur untuk naik dari `tahap`. Altar memotong harganya.
pub fn syarat_evolusi(tahap: u8, altar: u8) -> Option<(u8, u32, u16)> {
    let (level, sisik, inti) = *[(15, 400, 2), (30, 1200, 4)].get(tahap as usize)?;
    Some((level, sisik * (10 - altar.min(3) as u32) / 10, inti))
}

/// Pandai pusaka memotong harga.
pub fn harga_pusaka(p: &DataPusaka, pandai: u8) -> u32 {
    p.harga / 10 * (10 - pandai.min(3) as u32)
}

/// Banyak naga yang boleh menjelajah sekaligus.
pub fn muat_jelajah(kandang: u8) -> usize {
    kandang.min(3) as usize
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tugas {
    Kalahkan,
    Terbang,
    Tujuan,
    Makan,
    Misi,
    Lentera,
}

const TUGAS: [(Tugas, u16, &str); 6] = [
    (Tugas::Kalahkan, 15, "Kalahkan 15 bayangan"),
    (Tugas::Terbang, 8000, "Terbang sejauh 8 km"),
    (Tugas::Tujuan, 4, "Selesaikan 4 tujuan misi"),
    (Tugas::Makan, 1, "Suapi seekor naga"),
    (Tugas::Misi, 1, "Tamatkan satu misi"),
    (Tugas::Lentera, 6, "Kumpulkan 6 lentera misi"),
];

/// Tiga tugas hari itu; sama untuk semua pemain.
pub fn tugas_harian(hari: u32) -> [(Tugas, u16, &'static str); 3] {
    let mut a = Acak::baru(hari);
    let mut sisa = TUGAS.to_vec();
    std::array::from_fn(|_| {
        let i = ((a.f() * sisa.len() as f32) as usize).min(sisa.len().saturating_sub(1));
        sisa.swap_remove(i)
    })
}
