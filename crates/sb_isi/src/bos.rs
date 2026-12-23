//! 8 bos: Akar Murka, Watu Murka, Penelan Kapal, Kidung Beku, Geni Ulo, Kala Gelap, Raka, Sang Gerhana.
use sb_kontrak::Unsur;
use sb_kontrak::isi::SeranganBos::*;
use sb_kontrak::isi::*;
use sb_kontrak::tampil::Sosok;

const fn b(serangan: &'static [SeranganBos], jeda: f32, kalimat: &'static str) -> BabakBos {
    BabakBos { serangan, jeda, kalimat }
}

#[allow(clippy::too_many_arguments)]
const fn bos(nama: &'static str, gelar: &'static str, unsur: Unsur, nyawa: f32, serang: f32, jari: f32, terbang: bool, wujud: WujudBos, babak: [BabakBos; 3]) -> DataBos {
    DataBos { nama, gelar, unsur, nyawa, serang, jari, terbang, wujud, babak }
}

pub static BOS: &[DataBos] = &[
    bos("Akar Murka", "Beringin yang digerakkan gelap", Unsur::Tanah, 6200.0, 12.0, 22.0, false, WujudBos::Sosok(Sosok::AkarMurka), [
        b(&[Sulur, HujanPeluru], 3.4, "Akar-akar bangun dari sawah."),
        b(&[Sulur, Panggil, Cincin], 3.0, "Beringin itu mengguncang daunnya."),
        b(&[Terjang, Sulur, Cincin, HujanPeluru], 2.6, "Gelap di batangnya mulai retak."),
    ]),
    bos("Watu Murka", "Penjaga candi yang lupa siapa dirinya", Unsur::Tanah, 6200.0, 13.0, 20.0, false, WujudBos::Sosok(Sosok::WatuMurka), [
        b(&[Cincin, HujanPeluru], 3.4, "Pasir naik, batu bersuara."),
        b(&[Terjang, Cincin, Panggil], 3.0, "Relief di dadanya menyala merah."),
        b(&[SinarSapu, Terjang, Cincin], 2.6, "Ia mulai ingat, dan itu menyakitkan."),
    ]),
    bos("Penelan Kapal", "Gurita sebesar pulau", Unsur::Air, 4300.0, 13.0, 28.0, false, WujudBos::Sosok(Sosok::PenelanKapal), [
        b(&[Sulur, HujanPeluru], 3.3, "Laut menggelembung di bawahmu."),
        b(&[Hisap, Sulur, Panggil], 3.0, "Pusaran membuka mulutnya."),
        b(&[SinarSapu, Hisap, Sulur, Cincin], 2.6, "Lentera kapal berkedip di perutnya."),
    ]),
    bos("Kidung Beku", "Penyanyi es yang kesepian", Unsur::Es, 8400.0, 13.0, 16.0, true, WujudBos::Sosok(Sosok::KidungBeku), [
        b(&[Nyanyian, HujanPeluru], 3.3, "Dengarkan iramanya."),
        b(&[Nyanyian, SinarSapu, Panggil], 3.0, "Lagunya meninggi, aurora ikut bergetar."),
        b(&[Nyanyian, Terjang, SinarSapu, Cincin], 2.6, "Bait terakhir, dinyanyikan dengan suara parau."),
    ]),
    bos("Geni Ulo", "Ular api dari perut kawah", Unsur::Api, 6300.0, 14.0, 17.0, true, WujudBos::Naga(8), [
        b(&[HujanPeluru, Terjang], 3.2, "Kawah mendesis."),
        b(&[SinarSapu, Terjang, Sulur], 2.9, "Lahar naik mengikuti lilitannya."),
        b(&[Cincin, Terjang, SinarSapu, Panggil], 2.5, "Sisiknya putih panas."),
    ]),
    bos("Kala Gelap", "Raksasa waktu dari awan badai", Unsur::Petir, 6000.0, 14.0, 20.0, true, WujudBos::Naga(17), [
        b(&[Sulur, HujanPeluru, Panggil], 3.2, "Langit berdetak seperti jam rusak."),
        b(&[Cincin, SinarSapu, Sulur], 2.9, "Petir berjalan mundur."),
        b(&[Hisap, Terjang, Nyanyian, SinarSapu], 2.5, "Ia mencoba menelan fajar."),
    ]),
    bos("Raka", "Penunggang yang memilih gelap", Unsur::Bayangan, 6200.0, 14.0, 10.0, true, WujudBos::Naga(15), [
        b(&[HujanPeluru, Terjang], 3.0, "Kau masih mengikutiku?"),
        b(&[SinarSapu, Panggil, Terjang], 2.7, "Lentera tidak menyelamatkan siapa pun!"),
        b(&[Cincin, Terjang, HujanPeluru, SinarSapu], 2.4, "Kenapa kau tidak membenciku?"),
    ]),
    bos("Sang Gerhana", "Lapar yang menelan cahaya", Unsur::Bayangan, 6300.0, 15.0, 32.0, true, WujudBos::Sosok(Sosok::Gerhana), [
        b(&[HujanPeluru, Hisap, Panggil], 3.3, "Ia lapar sejak sebelum ada pagi."),
        b(&[Cincin, SinarSapu, Sulur, Hisap], 3.0, "Beri ia cahaya, jangan amarah."),
        b(&[Nyanyian, SinarSapu, Cincin, HujanPeluru], 2.7, "Di dalam gelap itu, sesuatu mulai hangat."),
    ]),
];
