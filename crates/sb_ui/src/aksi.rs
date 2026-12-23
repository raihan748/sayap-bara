//! Bentuk teks `AksiUi` di atribut `data-aksi`: bidang dipisah `:`, teks bebas di-escape persen.
use sb_kontrak::simpan::Setelan;
use sb_kontrak::ui::{AksiUi, HasilUi, LayarUi};

fn lolos(t: &str) -> String {
    t.replace('%', "%25").replace(':', "%3A")
}
fn pulih(t: &str) -> String {
    t.replace("%3A", ":").replace("%25", "%")
}
fn opsi(v: Option<u8>) -> String {
    v.map_or("-".into(), |v| v.to_string())
}

fn tulis_layar(l: &LayarUi) -> String {
    match l {
        LayarUi::Tidak => "tidak".into(),
        LayarUi::Peta => "peta".into(),
        LayarUi::Misi => "misi".into(),
        LayarUi::Formasi => "formasi".into(),
        LayarUi::Kandang(i) => format!("kandang:{i}"),
        LayarUi::Desa => "desa".into(),
        LayarUi::Harian => "harian".into(),
        LayarUi::Album => "album".into(),
        LayarUi::Setelan => "setelan".into(),
        LayarUi::ApiUnggun(v) => v.iter().fold("api".into(), |a, t| a + ":" + &lolos(t)),
        LayarUi::Hasil(h) => {
            let awal = format!("hasil:{}:{}:{}:{}", lolos(&h.judul), lolos(&h.kalimat), opsi(h.naga_baru), h.gagal as u8);
            h.baris.iter().fold(awal, |a, (k, v)| a + ":" + &lolos(k) + ":" + &lolos(v))
        }
    }
}

pub fn tulis_aksi(a: &AksiUi) -> String {
    match a {
        AksiUi::Buka(l) => format!("buka:{}", tulis_layar(l)),
        AksiUi::Tutup => "tutup".into(),
        AksiUi::PilihNaga { slot, id } => format!("pilih:{slot}:{}", opsi(*id)),
        AksiUi::BeriMakan(i) => format!("makan:{i}"),
        AksiUi::Evolusi(i) => format!("evolusi:{i}"),
        AksiUi::PasangPusaka { id, slot, pusaka } => format!("pasang:{id}:{slot}:{}", opsi(*pusaka)),
        AksiUi::BeliPusaka(i) => format!("beli-pusaka:{i}"),
        AksiUi::Bangun(i) => format!("bangun:{i}"),
        AksiUi::Latih(i) => format!("latih:{i}"),
        AksiUi::MulaiMisi(i) => format!("misi:{i}"),
        AksiUi::PergiPulau(i) => format!("pergi:{i}"),
        AksiUi::KirimJelajah { id, jam } => format!("jelajah:{id}:{jam}"),
        AksiUi::AmbilJelajah(i) => format!("jemput:{i}"),
        AksiUi::AmbilHarian(i) => format!("harian:{i}"),
        AksiUi::MulaiMenara => "menara".into(),
        AksiUi::MulaiGerhana => "gerhana".into(),
        AksiUi::Atur(s) => format!(
            "atur:{}:{}:{}:{}:{}:{}:{}:{}",
            s.musik, s.bunyi, s.kurangi_kilat as u8, s.kurangi_guncang as u8, s.teks_besar as u8, s.pola_unsur as u8, s.kesulitan, s.mutu
        ),
        AksiUi::Ekspor => "ekspor".into(),
        AksiUi::Impor(t) => format!("impor:{}", lolos(t)),
        AksiUi::Hapus => "hapus".into(),
        AksiUi::UlangiMisi => "ulangi".into(),
    }
}

fn angka(t: &str) -> Option<u8> {
    t.parse().ok()
}
fn mungkin(t: &str) -> Option<Option<u8>> {
    if t == "-" { Some(None) } else { angka(t).map(Some) }
}
fn ya(t: &str) -> Option<bool> {
    match t {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}
fn pecahan(t: &str) -> Option<f32> {
    t.parse().ok().filter(|v: &f32| v.is_finite())
}

fn baca_layar(b: &[&str]) -> Option<LayarUi> {
    Some(match b {
        ["tidak"] => LayarUi::Tidak,
        ["peta"] => LayarUi::Peta,
        ["misi"] => LayarUi::Misi,
        ["formasi"] => LayarUi::Formasi,
        ["kandang", i] => LayarUi::Kandang(angka(i)?),
        ["desa"] => LayarUi::Desa,
        ["harian"] => LayarUi::Harian,
        ["album"] => LayarUi::Album,
        ["setelan"] => LayarUi::Setelan,
        ["api", v @ ..] => LayarUi::ApiUnggun(v.iter().map(|t| pulih(t)).collect()),
        ["hasil", judul, kalimat, naga, gagal, v @ ..] if v.len() % 2 == 0 => LayarUi::Hasil(HasilUi {
            judul: pulih(judul),
            kalimat: pulih(kalimat),
            naga_baru: mungkin(naga)?,
            gagal: ya(gagal)?,
            baris: v.chunks_exact(2).filter_map(|p| Some((pulih(p.first()?), pulih(p.get(1)?)))).collect(),
        }),
        _ => return None,
    })
}

/// Isi atribut `data-aksi`, contoh `beli-pusaka:3`.
pub fn baca_aksi(teks: &str) -> Option<AksiUi> {
    let b: Vec<&str> = teks.split(':').collect();
    Some(match b.as_slice() {
        ["buka", sisa @ ..] => AksiUi::Buka(baca_layar(sisa)?),
        ["tutup"] => AksiUi::Tutup,
        ["pilih", s, i] => AksiUi::PilihNaga { slot: angka(s)?, id: mungkin(i)? },
        ["makan", i] => AksiUi::BeriMakan(angka(i)?),
        ["evolusi", i] => AksiUi::Evolusi(angka(i)?),
        ["pasang", i, s, p] => AksiUi::PasangPusaka { id: angka(i)?, slot: angka(s)?, pusaka: mungkin(p)? },
        ["beli-pusaka", i] => AksiUi::BeliPusaka(angka(i)?),
        ["bangun", i] => AksiUi::Bangun(angka(i)?),
        ["latih", i] => AksiUi::Latih(angka(i)?),
        ["misi", i] => AksiUi::MulaiMisi(angka(i)?),
        ["pergi", i] => AksiUi::PergiPulau(angka(i)?),
        ["jelajah", i, j] => AksiUi::KirimJelajah { id: angka(i)?, jam: angka(j)? },
        ["jemput", i] => AksiUi::AmbilJelajah(angka(i)?),
        ["harian", i] => AksiUi::AmbilHarian(angka(i)?),
        ["menara"] => AksiUi::MulaiMenara,
        ["gerhana"] => AksiUi::MulaiGerhana,
        ["atur", m, bu, kk, kg, tb, pu, kes, mutu] => AksiUi::Atur(Setelan {
            musik: pecahan(m)?,
            bunyi: pecahan(bu)?,
            kurangi_kilat: ya(kk)?,
            kurangi_guncang: ya(kg)?,
            teks_besar: ya(tb)?,
            pola_unsur: ya(pu)?,
            kesulitan: angka(kes)?,
            mutu: angka(mutu)?,
        }),
        ["ekspor"] => AksiUi::Ekspor,
        ["impor", t] => AksiUi::Impor(pulih(t)),
        ["hapus"] => AksiUi::Hapus,
        ["ulangi"] => AksiUi::UlangiMisi,
        _ => return None,
    })
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn semua_aksi_bolak_balik() {
        let hasil = HasilUi { judul: "a:b %3A".into(), kalimat: "".into(), baris: vec![("Sisik".into(), "+1:2".into())], naga_baru: Some(3), gagal: true };
        let mut semua: Vec<AksiUi> = [
            LayarUi::Tidak, LayarUi::Peta, LayarUi::Misi, LayarUi::Formasi, LayarUi::Kandang(7), LayarUi::Desa, LayarUi::Harian, LayarUi::Album,
            LayarUi::Setelan, LayarUi::ApiUnggun(vec![]), LayarUi::ApiUnggun(vec!["".into()]), LayarUi::ApiUnggun(vec!["x:y".into(), "%".into()]),
            LayarUi::Hasil(hasil), LayarUi::Hasil(HasilUi::default()),
        ]
        .map(AksiUi::Buka)
        .into();
        semua.extend([
            AksiUi::Tutup, AksiUi::PilihNaga { slot: 2, id: None }, AksiUi::PilihNaga { slot: 0, id: Some(23) }, AksiUi::BeriMakan(1), AksiUi::Evolusi(2),
            AksiUi::PasangPusaka { id: 1, slot: 2, pusaka: Some(3) }, AksiUi::PasangPusaka { id: 1, slot: 2, pusaka: None }, AksiUi::BeliPusaka(4),
            AksiUi::Bangun(5), AksiUi::Latih(2), AksiUi::MulaiMisi(41), AksiUi::PergiPulau(6), AksiUi::KirimJelajah { id: 3, jam: 12 },
            AksiUi::AmbilJelajah(3), AksiUi::AmbilHarian(2), AksiUi::MulaiMenara, AksiUi::MulaiGerhana,
            AksiUi::Atur(Setelan { musik: 0.1 + 0.2, teks_besar: true, ..Setelan::default() }), AksiUi::Ekspor,
            AksiUi::Impor("{\"versi\":1,\n\"a\":\"%\"}".into()), AksiUi::Hapus, AksiUi::UlangiMisi,
        ]);
        for a in semua {
            assert_eq!(baca_aksi(&tulis_aksi(&a)), Some(a.clone()), "{}", tulis_aksi(&a));
        }
        assert_eq!(baca_aksi("makan:999"), None);
        assert_eq!(baca_aksi("apa"), None);
    }
}
