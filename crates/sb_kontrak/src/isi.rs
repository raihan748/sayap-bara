//! Bentuk data isi permainan. Datanya sendiri ada di `sb_isi`.
use crate::tampil::Sosok;
use crate::ulti::TipeUlti;
use crate::{SifatNaga, Unsur};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Tubuh {
    Klasik,
    Wyvern,
    Ular,
    Amfiter,
    Kolosal,
    Pari,
}

impl Tubuh {
    pub const SEMUA: [Self; 6] = [Self::Klasik, Self::Wyvern, Self::Ular, Self::Amfiter, Self::Kolosal, Self::Pari];
    /// Nama berkas modelnya: `<nama>.sbm`, `<nama>_warna.webp`, `<nama>_tinggi.webp`.
    pub fn model(self) -> &'static str {
        ["bara", "wyvern", "ular", "amfiter", "kolosal", "pari"][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CaraDapat {
    Awal,
    /// Hadiah misi cerita dengan nomor ini.
    Misi(u8),
    /// Dijinakkan di `JenisTitik::SarangNaga` pulau ini, nomor titiknya.
    Jinak { pulau: u8, nomor: u8 },
    Rahasia,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JenisKeahlian {
    PeluruPencari,
    Ledakan,
    Perisai,
    Sembuh,
    Terjang,
    Hisap,
    Rantai,
    Beku,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Keahlian {
    pub nama: &'static str,
    pub jenis: JenisKeahlian,
    /// Detik sebelum bisa dipakai lagi, 8..14.
    pub jeda: f32,
    pub kuat: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DataNaga {
    pub nama: &'static str,
    pub unsur: Unsur,
    pub tubuh: Tubuh,
    pub peran: &'static str,
    pub kisah: &'static str,
    pub sifat: SifatNaga,
    /// Pengali kerusakan, 1 sama dengan Bara.
    pub serang: f32,
    pub skala: f32,
    /// sRGB 0xRRGGBB: sisik, selaput sayap, motif yang menyala.
    pub warna: [u32; 3],
    pub keahlian: Keahlian,
    pub dapat: CaraDapat,
}

/// Koreografi dasar yang bisa disusun menjadi jurus.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pola {
    Mandala,
    SinarMekar,
    GelombangKejut,
    MatahariJatuh,
    HujanTombak,
    Teratai,
    Topan,
    EmpatTopan,
    HutanTumbuh,
    CandiBangkit,
    GunungApi,
    NagaHantu,
    Kawanan,
    TebasKilat,
    BenangLilit,
    CincinGong,
    Ombak,
    LenteraPulang,
    Wayang,
    GerhanaTotal,
    DasarSamudra,
    SambaranBeruntun,
    TamanEs,
    ZirahWujud,
    BayanganKembar,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Babak {
    pub mulai: f32,
    pub lama: f32,
    pub pola: Pola,
    pub jumlah: u16,
    pub jari: f32,
    /// Porsi kerusakan jurus yang dibagikan babak ini; semua babak tingkat 1 berjumlah 1.
    pub porsi: f32,
    /// Kebangkitan terendah yang memunculkan babak ini, 1..3.
    pub tingkat: u8,
}

/// Nomor 0..24 jurus naga, 24..36 jurus ganda, 36 Nagaraja.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DataUlti {
    pub nama: &'static str,
    pub kalimat: &'static str,
    pub tipe: TipeUlti,
    pub unsur: Unsur,
    pub unsur2: Option<Unsur>,
    pub babak: &'static [Babak],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum JenisMusuh {
    Bayang,
    Kembar,
    Pelontar,
    Perisai,
    Penyelam,
    Kawanan,
    Pengikat,
    Penyanyi,
    Cermin,
    Penelan,
    Ranjau,
    Ubur,
    Topeng,
    PariInduk,
}

impl JenisMusuh {
    /// Rupa jenis ini di layar.
    pub fn sosok(self) -> crate::tampil::Sosok {
        use crate::tampil::Sosok;
        match self {
            Self::Bayang => Sosok::Bayang,
            Self::Kembar => Sosok::Kembar,
            Self::Pelontar => Sosok::Pelontar,
            Self::Perisai => Sosok::Perisai,
            Self::Penyelam => Sosok::Penyelam,
            Self::Kawanan => Sosok::Kawanan,
            Self::Pengikat => Sosok::Pengikat,
            Self::Penyanyi => Sosok::Penyanyi,
            Self::Cermin => Sosok::Cermin,
            Self::Penelan => Sosok::Penelan,
            Self::Ranjau => Sosok::Ranjau,
            Self::Ubur => Sosok::Ubur,
            Self::Topeng => Sosok::Topeng,
            Self::PariInduk => Sosok::PariInduk,
        }
    }

    pub const SEMUA: [Self; 14] = [
        Self::Bayang, Self::Kembar, Self::Pelontar, Self::Perisai, Self::Penyelam, Self::Kawanan, Self::Pengikat,
        Self::Penyanyi, Self::Cermin, Self::Penelan, Self::Ranjau, Self::Ubur, Self::Topeng, Self::PariInduk,
    ];
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DataMusuh {
    pub jenis: JenisMusuh,
    pub nama: &'static str,
    /// Cara mengalahkannya, untuk Album.
    pub petunjuk: &'static str,
    /// Pada level 1.
    pub nyawa: f32,
    pub serang: f32,
    pub laju: f32,
    pub jari: f32,
    pub xp: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SeranganBos {
    HujanPeluru,
    Cincin,
    SinarSapu,
    Terjang,
    Panggil,
    Sulur,
    Hisap,
    Nyanyian,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum WujudBos {
    Sosok(Sosok),
    /// Digambar sebagai naga bernomor ini, berwarna gelap dan lebih besar.
    Naga(u8),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BabakBos {
    pub serangan: &'static [SeranganBos],
    pub jeda: f32,
    pub kalimat: &'static str,
}

/// Urutan: Akar Murka, Watu Murka, Penelan Kapal, Kidung Beku, Geni Ulo, Kala Gelap, Raka, Sang Gerhana.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DataBos {
    pub nama: &'static str,
    pub gelar: &'static str,
    pub unsur: Unsur,
    pub nyawa: f32,
    pub serang: f32,
    pub jari: f32,
    pub terbang: bool,
    pub wujud: WujudBos,
    pub babak: [BabakBos; 3],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum JenisTitik {
    /// Pusat pemukiman atau tempat aman, selalu nomor 0.
    Desa,
    /// 8 menara cahaya yang direbut.
    Menara,
    /// 15 peti tersembunyi.
    Peti,
    /// Garis mulai 4 balapan; gerbangnya dari `Medan::gerbang`.
    Balapan,
    /// 5 teka-teki: nyalakan lentera berurutan.
    Teka,
    /// 4 sarang naga liar.
    SarangNaga,
    /// 6 tempat orang yang menunggu dijemput.
    Warga,
    /// 6 arena tempur kecil, lapang.
    Arena,
    /// 1 arena bos.
    Sarang,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Titik {
    pub jenis: JenisTitik,
    pub nomor: u8,
    /// Di permukaan tanah atau laut.
    pub pos: glam::Vec3,
    pub jari: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tokoh {
    Pencerita,
    Pemain,
    Wulan,
    Raka,
    Topeng,
    Kala,
    Gerhana,
    Warga(&'static str),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ucap {
    pub siapa: Tokoh,
    pub teks: &'static str,
}

pub type Tempat = (JenisTitik, u8);

/// Satu langkah misi. `teks` tampil di papan permainan, kata kerja di depan.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tujuan {
    Ke { di: Tempat, teks: &'static str },
    Kalahkan { di: Tempat, musuh: &'static [(JenisMusuh, u8)], teks: &'static str },
    /// Kumpulkan lentera melayang di sekitar tempat itu; `detik` 0 berarti tanpa batas.
    Kumpul { di: Tempat, jumlah: u8, detik: f32, teks: &'static str },
    /// Lewati gerbang balapan ke-n sebelum waktu habis.
    Gerbang { nomor: u8, detik: f32, teks: &'static str },
    /// Kawal lentera besar yang melayang dari satu tempat ke tempat lain.
    Kawal { dari: Tempat, ke: Tempat, musuh: &'static [(JenisMusuh, u8)], teks: &'static str },
    Pertahankan { di: Tempat, detik: f32, musuh: &'static [(JenisMusuh, u8)], teks: &'static str },
    /// Tetap dekat dengan Penunggang Topeng selama sekian detik.
    Kejar { dari: Tempat, detik: f32, teks: &'static str },
    /// Cahaya bekal terus berkurang; singgahi lentera sebelum padam.
    Gelap { ke: Tempat, detik: f32, teks: &'static str },
    /// Mendarat di dekat seseorang.
    Jemput { nomor: u8, siapa: &'static str, teks: &'static str },
    Bos { bos: u8, teks: &'static str },
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Hadiah {
    pub xp: u32,
    pub sisik: u32,
    pub inti: Option<Unsur>,
    pub naga: Option<u8>,
    pub pusaka: Option<u8>,
}

/// Misi utama 0..42, enam per pulau, berurutan.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DataMisi {
    pub pulau: u8,
    pub nama: &'static str,
    pub ringkas: &'static str,
    pub buka: &'static [Ucap],
    pub tujuan: &'static [Tujuan],
    /// Percakapan di udara, satu bagian per tujuan; boleh kosong.
    pub sela: &'static [&'static [Ucap]],
    pub tutup: &'static [Ucap],
    pub hadiah: Hadiah,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DataPulau {
    pub nama: &'static str,
    pub kalimat: &'static str,
    /// Asal rumah dan benda adat di pulau ini, satu kalimat.
    pub adat: &'static str,
    pub unsur: Unsur,
    pub level: u8,
    pub musuh: &'static [JenisMusuh],
    pub bos: u8,
}

/// Mengubah perilaku, bukan sekadar menambah angka.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EfekPusaka {
    TukikMembekukan,
    KepakMembakar,
    HindarMeledak,
    SemburBercabang,
    MeterDariHindar,
    PulihDariReaksi,
    PerisaiSaatGenting,
    PeluruPencari,
    LajuTempur,
    TenagaSaatMenang,
    ReaksiLebar,
    GantiMenyambar,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DataPusaka {
    pub nama: &'static str,
    pub kalimat: &'static str,
    pub efek: EfekPusaka,
    pub harga: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DataBangunan {
    pub nama: &'static str,
    /// Manfaat tiap tingkat.
    pub manfaat: [&'static str; 3],
    pub harga: [u32; 3],
}
