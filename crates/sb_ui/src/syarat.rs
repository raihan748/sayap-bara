//! Harga dan syarat yang dipakai untuk menjelaskan tombol. Kontrak belum memuatnya,
//! jadi simulasi harus memakai angka yang sama dengan ini.

pub const HARGA_MAKAN: u32 = 20;
/// Menurut tahap sekarang: level, Sisik, Inti Unsur.
pub const SYARAT_EVOLUSI: [(u8, u32, u16); 2] = [(15, 200, 1), (30, 500, 3)];
pub const BATAS_LATIH: u8 = 5;
pub const TARGET_HARIAN: [u16; 3] = [3, 3, 3];
pub const PILIHAN_JAM: [u8; 4] = [2, 4, 8, 12];

/// Banyak naga yang boleh menjelajah sekaligus, menurut tingkat Kandang.
pub fn muat_jelajah(kandang: u8) -> usize {
    kandang.clamp(1, 3) as usize
}
