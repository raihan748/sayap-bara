//! Perintah gambar sekali pakai: simulasi mengirimnya tiap bingkai, penggambar tidak menyimpan apa pun kecuali butir.
use crate::KeadaanNaga;
use glam::{Quat, Vec3};

/// Papan cahaya yang selalu menghadap kamera; juga bentuk butir.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Papan {
    Cahaya,
    Api,
    Asap,
    Bintang,
    Kelopak,
    Salju,
    Percik,
    Kunang,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Bola {
    Surya,
    Gerhana,
    Es,
    Air,
    Petir,
    Gelap,
    Perisai,
    Peluru,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Sinar {
    Cahaya,
    /// Bergerigi dan bercabang, berubah menurut benih.
    Petir,
    Benang,
}

/// Benda padat dari `benda.sbm`; nama jaringnya sama dengan nama di sini, huruf kecil.
/// Ukuran dasar kira-kira 1 meter, titik asal di dasar benda, tegak ke +y.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Benda {
    Tombak,
    Kristal,
    Batu,
    Stupa,
    Candi,
    Pohon,
    Akar,
    Lentera,
    Tulang,
    Gong,
    Peti,
    Telur,
    Gerbang,
    Menara,
    Orang,
    Perahu,
    /// Nenek Wulan: kebaya, jarik parang, tongkat.
    Wulan,
    /// Raka kecil, lentera terangkat.
    Raka,
    /// Pelita terbang dari kertas; ratusan ekor di langit digambar oleh `cahaya.rs`.
    Pelita,
    /// Pecahan arang yang dilontarkan musuh; berpusat di titik asal, runcing ke +z.
    Peluru,
}

impl Benda {
    pub const NAMA: [&'static str; 20] = [
        "tombak", "kristal", "batu", "stupa", "candi", "pohon", "akar", "lentera", "tulang", "gong", "peti", "telur", "gerbang", "menara", "orang", "perahu",
        "wulan", "raka", "pelita", "peluru",
    ];
}

/// Makhluk dari `musuh.sbm`; menghadap +z, titik asal di tengah badan, jari-jari kira-kira 1.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Sosok {
    Bayang,
    Kembar,
    Pelontar,
    Perisai,
    Penyelam,
    Pengikat,
    Penyanyi,
    Cermin,
    Penelan,
    Ranjau,
    Ubur,
    Topeng,
    PariInduk,
    /// Seekor gagak abu; satu musuh Kawanan terdiri atas sembilan ekor.
    Kawanan,
    AkarMurka,
    WatuMurka,
    PenelanKapal,
    KidungBeku,
    /// Nenek Wulan: kebaya, jarik parang, tongkat.
    Wulan,
    /// Raka kecil dengan lentera terangkat.
    Raka,
    /// Sang Gerhana: kepala Kala Rahu berambut korona, dua tangan melayang.
    Gerhana,
    /// Si Penunggang Topeng dan naga ungunya; `Topeng` hanyalah pasukannya.
    SiTopeng,
}

impl Sosok {
    /// Empat belas yang pertama adalah musuh kecil; bagi mereka juga `fase` adalah detik.
    pub const MUSUH: usize = 14;
    pub const NAMA: [&'static str; 22] = [
        "bayang", "kembar", "pelontar", "perisai", "penyelam", "pengikat", "penyanyi", "cermin", "penelan", "ranjau", "ubur", "topeng", "pariinduk", "kawanan",
        "akarmurka", "watumurka", "penelankapal", "kidungbeku", "wulan", "raka", "gerhana", "sitopeng",
    ];

    /// Nomor urut di antara yang bertulang dan punya rekaman gerak: empat bos, Wulan, Raka, Sang Gerhana, Penunggang Topeng.
    /// Bagi mereka `fase` adalah detik.
    pub fn bertulang(self) -> Option<usize> {
        (self as usize).checked_sub(Sosok::AkarMurka as usize)
    }
}

/// Warna sRGB 0..1 dan alfa. `nyala` 0..1 menjadi kekuatan bloom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gambar {
    Papan { jenis: Papan, pos: Vec3, jari: f32, putar: f32, warna: [f32; 4], nyala: f32 },
    Bola { jenis: Bola, pos: Vec3, jari: f32, warna: [f32; 4], nyala: f32 },
    Cincin { pos: Vec3, normal: Vec3, jari: f32, tebal: f32, warna: [f32; 4] },
    /// Lingkaran bermotif batik; `motif` 0..8 mengikuti nomor unsur, `buka` 0..1 mekar dari tengah.
    Mandala { motif: u8, pos: Vec3, normal: Vec3, jari: f32, putar: f32, buka: f32, warna: [f32; 4] },
    Sinar { jenis: Sinar, dari: Vec3, ke: Vec3, tebal: f32, warna: [f32; 4], benih: u32 },
    /// Puting beliung; `pos` di dasarnya.
    Corong { pos: Vec3, jari: f32, tinggi: f32, putar: f32, warna: [f32; 4] },
    /// Dinding air yang bergerak ke `arah`.
    Ombak { pos: Vec3, arah: Vec3, lebar: f32, tinggi: f32, warna: [f32; 4] },
    Benda { jenis: Benda, pos: Vec3, putaran: Quat, skala: Vec3, warna: [f32; 4], nyala: f32 },
    /// `fase` menggerakkan kepak dan ayun, `luka` 0..1 kilat putih saat terkena.
    /// `aksi`: 0 diam, 1 menyerang atau mengangkat lentera, 2 meraung atau memanggil, 3 kenyang (hanya Sang Gerhana); lalu porsinya 0..1.
    Sosok { jenis: Sosok, pos: Vec3, putaran: Quat, skala: f32, fase: f32, luka: f32, warna: [f32; 4], nyala: f32, aksi: [f32; 2] },
    /// Lepaskan butir baru sekarang; penggambar yang menggerakkannya sampai mati.
    Butir { jenis: Papan, pos: Vec3, laju: Vec3, sebar: f32, jumlah: u16, umur: f32, besar: f32, jatuh: f32, warna: [f32; 4], nyala: f32 },
    /// Menggelapkan atau mewarnai seluruh layar.
    Tirai { warna: [f32; 4] },
    /// Layar kelir wayang: dunia jadi siluet, `kuat` 0..1.
    Wayang { kuat: f32 },
}

/// Seekor naga yang tampil. Yang pertama milik pemain, sisanya bos atau bayangan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NagaTampil {
    pub id: u8,
    pub keadaan: KeadaanNaga,
    pub skala: f32,
    /// 0 muda, 1 dewasa, 2 purba.
    pub tahap: u8,
    /// 0..4 corak batik.
    pub corak: u8,
    /// 0 padat, 1 tubuh cahaya tembus pandang.
    pub hantu: f32,
    /// 0 biasa, 1 dikuasai gelap.
    pub gelap: f32,
}
