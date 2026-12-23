//! Seluruh kemajuan pemain. Bidang baru wajib punya nilai awal supaya simpanan lama tetap terbaca.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct NagaPunya {
    pub id: u8,
    pub level: u8,
    pub xp: u32,
    /// 1..10
    pub ikatan: u8,
    pub ikatan_xp: u32,
    pub tahap: u8,
    pub corak: u8,
    pub pusaka: [Option<u8>; 3],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Telur {
    pub naga: u8,
    pub corak: u8,
    /// Meter terbang sebelum menetas.
    pub sisa: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Jelajah {
    pub naga: u8,
    /// Detik sejak 1970.
    pub mulai: f64,
    pub jam: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Harian {
    /// Hari sejak 1970 menurut jam perangkat.
    pub hari: u32,
    pub maju: [u16; 3],
    pub diambil: [bool; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setelan {
    pub musik: f32,
    pub bunyi: f32,
    pub kurangi_kilat: bool,
    pub kurangi_guncang: bool,
    pub teks_besar: bool,
    pub pola_unsur: bool,
    /// 0 santai, 1 biasa, 2 sulit.
    pub kesulitan: u8,
    /// 0 otomatis, 1..3.
    pub mutu: u8,
}

impl Default for Setelan {
    fn default() -> Self {
        Self { musik: 0.7, bunyi: 0.8, kurangi_kilat: false, kurangi_guncang: false, teks_besar: false, pola_unsur: false, kesulitan: 1, mutu: 0 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Simpanan {
    pub versi: u32,
    pub naga: Vec<NagaPunya>,
    /// Nomor naga (bukan urutan di `naga`).
    pub formasi: [Option<u8>; 3],
    pub sisik: u32,
    pub inti: [u16; 8],
    pub misi_selesai: Vec<u8>,
    pub pulau: u8,
    /// Pulau tertinggi yang boleh didatangi.
    pub pulau_terbuka: u8,
    /// `kode_titik` yang sudah selesai.
    pub titik: Vec<u32>,
    /// Waktu terbaik balapan menurut `kode_titik`.
    pub rekor: Vec<(u32, f32)>,
    pub bangunan: [u8; 8],
    /// Pusaka yang dimiliki, nomor di `sb_isi::PUSAKA`.
    pub pusaka: Vec<u8>,
    /// Angin, Bara, Lentera.
    pub penunggang: [u8; 3],
    pub poin: u16,
    pub telur: Vec<Telur>,
    pub jelajah: Vec<Jelajah>,
    pub kartu: Vec<u8>,
    pub lentera: u32,
    pub hari_terakhir: u32,
    pub harian: Harian,
    pub menara_tertinggi: u32,
    pub gerhana: u8,
    pub album_musuh: u32,
    pub album_ulti: u64,
    pub waktu_main: f64,
    pub tamat: bool,
    pub setelan: Setelan,
}

impl Default for Simpanan {
    fn default() -> Self {
        Self {
            versi: 1,
            naga: vec![NagaPunya { id: 0, level: 1, ikatan: 1, ..Default::default() }],
            formasi: [Some(0), None, None],
            sisik: 0,
            inti: [0; 8],
            misi_selesai: vec![],
            pulau: 0,
            pulau_terbuka: 0,
            titik: vec![],
            rekor: vec![],
            bangunan: [0; 8],
            pusaka: vec![],
            penunggang: [0; 3],
            poin: 0,
            telur: vec![],
            jelajah: vec![],
            kartu: vec![],
            lentera: 0,
            hari_terakhir: 0,
            harian: Harian::default(),
            menara_tertinggi: 0,
            gerhana: 0,
            album_musuh: 0,
            album_ulti: 0,
            waktu_main: 0.0,
            tamat: false,
            setelan: Setelan::default(),
        }
    }
}

impl Simpanan {
    pub fn punya(&self, id: u8) -> Option<&NagaPunya> {
        self.naga.iter().find(|n| n.id == id)
    }
}

pub fn kode_titik(pulau: u8, jenis: crate::isi::JenisTitik, nomor: u8) -> u32 {
    pulau as u32 * 10_000 + jenis as u32 * 100 + nomor as u32
}
