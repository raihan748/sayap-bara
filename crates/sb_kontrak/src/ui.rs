//! Isi layar permainan dan kemauan pemain dari menu.
use crate::simpan::Setelan;
use crate::Unsur;

#[derive(Clone, Debug, PartialEq)]
pub enum LayarUi {
    Tidak,
    /// Menu utama dalam permainan, dibuka dengan Tab atau tombol menu.
    Peta,
    Misi,
    Formasi,
    Kandang(u8),
    Desa,
    Harian,
    Album,
    Setelan,
    /// Sebelum berhenti: tiga hal yang hampir tercapai.
    ApiUnggun(Vec<String>),
    Hasil(HasilUi),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct HasilUi {
    pub judul: String,
    pub kalimat: String,
    /// Contoh: ("Sisik", "+120").
    pub baris: Vec<(String, String)>,
    pub naga_baru: Option<u8>,
    pub gagal: bool,
}

/// Ditulis pada atribut `data-aksi`, lihat `sb_ui::aksi`.
#[derive(Clone, Debug, PartialEq)]
pub enum AksiUi {
    Buka(LayarUi),
    Tutup,
    PilihNaga { slot: u8, id: Option<u8> },
    BeriMakan(u8),
    Evolusi(u8),
    PasangPusaka { id: u8, slot: u8, pusaka: Option<u8> },
    BeliPusaka(u8),
    Bangun(u8),
    Latih(u8),
    MulaiMisi(u8),
    PergiPulau(u8),
    KirimJelajah { id: u8, jam: u8 },
    AmbilJelajah(u8),
    AmbilHarian(u8),
    MulaiMenara,
    MulaiGerhana,
    Atur(Setelan),
    Ekspor,
    Impor(String),
    Hapus,
    UlangiMisi,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HudNaga {
    pub id: u8,
    pub nyawa: f32,
    pub ulti: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HudSasaran {
    pub nama: &'static str,
    pub nyawa: f32,
    pub unsur: Unsur,
    pub zirah: bool,
    /// Letak di layar 0..1, kiri atas nol.
    pub layar: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Penunjuk {
    /// Sudah dijepit ke tepi bila di luar layar.
    pub layar: [f32; 2],
    pub di_dalam: bool,
    pub jarak: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AngkaLayang {
    pub layar: [f32; 2],
    pub teks: String,
    pub kuat: i8,
    /// 0 baru, 1 hilang.
    pub umur: f32,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct HudData {
    pub naga: [Option<HudNaga>; 3],
    pub aktif: u8,
    /// 0 siap, 1 baru dipakai.
    pub keahlian: f32,
    pub sasaran: Option<HudSasaran>,
    /// nama, gelar, nyawa 0..1, babak 0..3
    pub bos: Option<(&'static str, &'static str, f32, u8)>,
    pub tujuan: Option<(String, Option<(u16, u16)>, Option<f32>)>,
    pub penunjuk: Option<Penunjuk>,
    /// Siapa dan kalimatnya.
    pub ucap: Option<(&'static str, &'static str)>,
    pub angka: Vec<AngkaLayang>,
    pub beruntun: u32,
    /// Nama jurus yang sedang dimainkan.
    pub judul_ulti: Option<(&'static str, Unsur)>,
    pub boleh_ganda: bool,
    pub tempur: bool,
}
