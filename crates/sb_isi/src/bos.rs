//! 8 bos: Akar Murka, Watu Murka, Penelan Kapal, Kidung Beku, Geni Ulo, Kala Gelap, Raka, Sang Gerhana.
use sb_kontrak::Unsur;
use sb_kontrak::isi::*;
use sb_kontrak::tampil::Sosok;

const B: BabakBos = BabakBos { serangan: &[SeranganBos::HujanPeluru], jeda: 3.0, kalimat: "" };
pub static BOS: &[DataBos] = &[DataBos {
    nama: "Akar Murka",
    gelar: "Beringin yang digerakkan gelap",
    unsur: Unsur::Tanah,
    nyawa: 4000.0,
    serang: 12.0,
    jari: 22.0,
    terbang: false,
    wujud: WujudBos::Sosok(Sosok::AkarMurka),
    babak: [B, B, B],
}];
