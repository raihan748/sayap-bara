//! Papan tempur: nilai dibandingkan dulu, sehingga DOM hanya disentuh saat berubah.
use crate::rupa::{bentuk_unsur, esc, lambang, nama_unsur, warna_unsur};
use sb_kontrak::ui::HudData;
use std::collections::HashMap;

pub const KOLAM: usize = 16;
const POTRET: [&str; 3] = ["ui-p0", "ui-p1", "ui-p2"];
const ANGKA: [&str; KOLAM] = [
    "ui-a0", "ui-a1", "ui-a2", "ui-a3", "ui-a4", "ui-a5", "ui-a6", "ui-a7", "ui-a8", "ui-a9", "ui-a10", "ui-a11", "ui-a12", "ui-a13", "ui-a14", "ui-a15",
];

/// Satu perubahan pada unsur dengan id tertentu.
#[derive(Clone, Debug, PartialEq)]
pub enum Ubah {
    Tampak(&'static str, bool),
    Teks(&'static str, String),
    Html(&'static str, String),
    Gaya(&'static str, &'static str, String),
    Kelas(&'static str, &'static str, bool),
}

/// Kerangka tetap papan tempur, dibuat sekali.
pub fn rangka() -> String {
    let potret: String = POTRET
        .iter()
        .enumerate()
        .map(|(i, id)| format!(r#"<div id="{id}" class="ui-potret" data-tombol="naga{}" hidden><span id="{id}-r" class="ui-inisial"></span><span class="ui-nyawa"><i id="{id}-n"></i></span></div>"#, i + 1))
        .collect();
    let angka: String = ANGKA.iter().map(|id| format!(r#"<span id="{id}" class="ui-angka" hidden></span>"#)).collect();
    let sentuh: String = [
        ("sembur", "Sembur", "M3 12c6-1 9-4 12-9 0 4 2 6 6 9-4 3-6 5-6 9-3-5-6-8-12-9Z"),
        ("keahlian", "Keahlian", "M12 2 15 9h7l-6 5 2 8-6-5-6 5 2-8-6-5h7Z"),
        ("ulti", "Jurus", "M12 1 16 8 23 12 16 16 12 23 8 16 1 12 8 8ZM12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8Z"),
        ("menu", "Menu", "M3 5h18v3H3ZM3 11h18v3H3ZM3 17h18v3H3Z"),
    ]
    .iter()
    .map(|(t, n, d)| format!(r#"<div id="ui-t-{t}" class="tombol ui-t-{t}" data-tombol="{t}"><svg viewBox="0 0 24 24"><path d="{d}"/></svg><span>{n}</span></div>"#))
    .collect();
    format!(
        concat!(
            r#"<div id="ui-hud" class="ui-hud"><div class="ui-regu">{potret}<div id="ui-jeda" class="ui-jeda">Keahlian <b id="ui-jeda-t">siap</b></div></div>"#,
            r#"<div id="ui-tujuan" class="ui-tujuan" hidden><p id="ui-tujuan-t"></p><p id="ui-tujuan-k" class="ui-maju"></p></div>"#,
            r#"<div id="ui-arah" class="ui-titik" hidden><i id="ui-arah-p" class="ui-panah"></i><span id="ui-arah-j"></span></div>"#,
            r#"<div id="ui-sasaran" class="ui-titik ui-sasaran" hidden><p id="ui-sasaran-n"></p><span class="ui-nyawa"><i id="ui-sasaran-h"></i></span></div>"#,
            r#"<div id="ui-bos" class="ui-bos" hidden><p id="ui-bos-n"></p><span class="ui-nyawa"><i id="ui-bos-h"></i></span><p id="ui-bos-b"></p></div>"#,
            r#"<div id="ui-ucap" class="ui-ucap" role="status" hidden><b id="ui-ucap-s"></b> <span id="ui-ucap-t"></span></div>"#,
            r#"<p id="ui-beruntun" class="ui-beruntun" hidden></p><p id="ui-judul" class="ui-judul" hidden></p>"#,
            r#"<p id="ui-ganda" class="ui-ganda" hidden>Tahan tombol jurus untuk jurus ganda</p>{angka}<div class="ui-sentuh" aria-hidden="true">{sentuh}</div></div>"#
        ),
        potret = potret,
        angka = angka,
        sentuh = sentuh
    )
}

#[derive(Default)]
pub struct Hud {
    lalu: HashMap<(&'static str, &'static str), String>,
}

fn persen(v: f32) -> u32 {
    (v.clamp(0.0, 1.0) * 100.0).round() as u32
}
fn geser(layar: [f32; 2]) -> String {
    let [x, y] = layar.map(|v| if v.is_finite() { v.clamp(-1.0, 2.0) * 100.0 } else { 0.0 });
    format!("translate3d({x:.1}vw,{y:.1}vh,0)")
}

struct Catat<'a> {
    lalu: &'a mut HashMap<(&'static str, &'static str), String>,
    keluar: Vec<Ubah>,
}

impl Catat<'_> {
    fn baru(&mut self, id: &'static str, apa: &'static str, v: &str) -> bool {
        if self.lalu.get(&(id, apa)).is_some_and(|l| l == v) {
            return false;
        }
        self.lalu.insert((id, apa), v.into());
        true
    }
    fn tampak(&mut self, id: &'static str, v: bool) {
        if self.baru(id, "tampak", if v { "1" } else { "" }) {
            self.keluar.push(Ubah::Tampak(id, v));
        }
    }
    fn teks(&mut self, id: &'static str, v: String) {
        if self.baru(id, "teks", &v) {
            self.keluar.push(Ubah::Teks(id, v));
        }
    }
    fn html(&mut self, id: &'static str, v: String) {
        if self.baru(id, "html", &v) {
            self.keluar.push(Ubah::Html(id, v));
        }
    }
    fn gaya(&mut self, id: &'static str, sifat: &'static str, v: String) {
        if self.baru(id, sifat, &v) {
            self.keluar.push(Ubah::Gaya(id, sifat, v));
        }
    }
    fn kelas(&mut self, id: &'static str, kelas: &'static str, v: bool) {
        if self.baru(id, kelas, if v { "1" } else { "" }) {
            self.keluar.push(Ubah::Kelas(id, kelas, v));
        }
    }
}

impl Hud {
    pub fn ubah(&mut self, h: &HudData) -> Vec<Ubah> {
        let mut c = Catat { lalu: &mut self.lalu, keluar: vec![] };
        c.kelas("ui-hud", "ui-tempur", h.tempur);
        let isi = [("ui-p0-r", "ui-p0-n"), ("ui-p1-r", "ui-p1-n"), ("ui-p2-r", "ui-p2-n")];
        for (((i, id), n), (rupa, nyawa)) in POTRET.into_iter().enumerate().zip(h.naga).zip(isi) {
            c.tampak(id, n.is_some());
            let Some(n) = n else { continue };
            let d = sb_isi::naga(n.id);
            let awal: String = d.nama.chars().take(1).collect();
            c.html(
                rupa,
                format!(
                    r#"<svg viewBox="0 0 24 24" role="img" aria-label="{}, {}"><path fill="{}" d="{}"/></svg><b>{}</b>"#,
                    esc(d.nama),
                    nama_unsur(d.unsur),
                    warna_unsur(d.unsur),
                    bentuk_unsur(d.unsur),
                    esc(&awal)
                ),
            );
            c.gaya(nyawa, "width", format!("{}%", persen(n.nyawa)));
            c.gaya(id, "--ulti", format!("{}%", persen(n.ulti)));
            c.kelas(id, "ui-penuh", n.ulti >= 1.0);
            c.kelas(id, "ui-aktif", h.aktif as usize == i);
            c.kelas(id, "ui-tumbang", n.nyawa <= 0.0);
        }
        c.gaya("ui-jeda", "--jeda", format!("{}%", persen(h.keahlian)));
        c.teks("ui-jeda-t", if h.keahlian <= 0.0 { "siap".into() } else { "mengisi".into() });

        c.tampak("ui-tujuan", h.tujuan.is_some());
        if let Some((teks, maju, waktu)) = &h.tujuan {
            c.teks("ui-tujuan-t", teks.clone());
            let mut k = maju.map_or(String::new(), |(a, b)| format!("{a} dari {b}"));
            if let Some(w) = waktu {
                let w = w.max(0.0).ceil() as u32;
                k += &format!("{}{}:{:02}", if k.is_empty() { "" } else { ", " }, w / 60, w % 60);
            }
            c.teks("ui-tujuan-k", k);
        }

        c.tampak("ui-arah", h.penunjuk.is_some());
        if let Some(p) = h.penunjuk {
            c.gaya("ui-arah", "transform", geser(p.layar));
            c.kelas("ui-arah", "ui-luar", !p.di_dalam);
            let sudut = if p.di_dalam { 90.0 } else { (p.layar[1] - 0.5).atan2(p.layar[0] - 0.5).to_degrees() };
            c.gaya("ui-arah-p", "transform", format!("rotate({sudut:.0}deg)"));
            c.teks("ui-arah-j", format!("{:.0} m", p.jarak.max(0.0)));
        }

        c.tampak("ui-sasaran", h.sasaran.is_some());
        if let Some(s) = &h.sasaran {
            c.gaya("ui-sasaran", "transform", geser(s.layar));
            c.html("ui-sasaran-n", format!("{} {}{}", lambang(s.unsur), esc(s.nama), if s.zirah { ", berzirah" } else { "" }));
            c.gaya("ui-sasaran-h", "width", format!("{}%", persen(s.nyawa)));
        }

        c.tampak("ui-bos", h.bos.is_some());
        if let Some((nama, gelar, nyawa, babak)) = h.bos {
            c.html("ui-bos-n", format!("<b>{}</b> {}", esc(nama), esc(gelar)));
            c.gaya("ui-bos-h", "width", format!("{}%", persen(nyawa)));
            c.teks("ui-bos-b", format!("Babak {} dari 3", babak.min(2) + 1));
        }

        c.tampak("ui-ucap", h.ucap.is_some());
        if let Some((siapa, teks)) = h.ucap {
            c.teks("ui-ucap-s", siapa.into());
            c.teks("ui-ucap-t", teks.into());
        }

        c.tampak("ui-beruntun", h.beruntun >= 2);
        if h.beruntun >= 2 {
            c.teks("ui-beruntun", format!("Beruntun {}", h.beruntun));
        }
        c.tampak("ui-judul", h.judul_ulti.is_some());
        if let Some((nama, u)) = h.judul_ulti {
            c.html("ui-judul", format!("{} {}", lambang(u), esc(nama)));
        }
        c.tampak("ui-ganda", h.boleh_ganda);

        for (i, id) in ANGKA.into_iter().enumerate() {
            // bila lebih banyak dari kolam, yang terbaru (akhir daftar) yang dipakai
            let a = h.angka.get(h.angka.len().saturating_sub(KOLAM) + i);
            c.tampak(id, a.is_some());
            let Some(a) = a else { continue };
            c.teks(id, a.teks.clone());
            c.gaya(id, "transform", geser([a.layar[0], a.layar[1] - a.umur * 0.05]));
            c.gaya(id, "opacity", format!("{:.1}", 1.0 - a.umur.clamp(0.0, 1.0).powi(2)));
            c.kelas(id, "ui-kuat", a.kuat > 0);
            c.kelas(id, "ui-lemah", a.kuat < 0);
        }
        c.keluar
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use sb_kontrak::Unsur;
    use sb_kontrak::ui::{AngkaLayang, HudNaga, HudSasaran, Penunjuk};

    #[test]
    fn data_sama_tidak_menyentuh_dom_dan_setiap_id_ada() {
        let h = HudData {
            naga: [Some(HudNaga { id: 0, nyawa: 0.5, ulti: 1.0 }), None, None],
            sasaran: Some(HudSasaran { nama: "<x>", nyawa: 1.0, unsur: Unsur::Es, zirah: true, layar: [0.5, 0.5] }),
            bos: Some(("A", "B", 0.3, 9)),
            tujuan: Some(("Terbang".into(), Some((1, 3)), Some(61.0))),
            penunjuk: Some(Penunjuk { layar: [1.0, 0.5], di_dalam: false, jarak: 1234.4 }),
            ucap: Some(("Wulan", "Hai")),
            angka: (0..40).map(|i| AngkaLayang { layar: [0.1, 0.1], teks: i.to_string(), kuat: 1, umur: 0.0 }).collect(),
            beruntun: 3,
            judul_ulti: Some(("Surya", Unsur::Api)),
            boleh_ganda: true,
            ..Default::default()
        };
        let mut hud = Hud::default();
        let u = hud.ubah(&h);
        assert!(u.contains(&Ubah::Teks("ui-a15", "39".into())));
        assert!(u.contains(&Ubah::Teks("ui-tujuan-k", "1 dari 3, 1:01".into())));
        let r = rangka();
        for x in &u {
            let (Ubah::Tampak(id, _) | Ubah::Teks(id, _) | Ubah::Html(id, _) | Ubah::Gaya(id, ..) | Ubah::Kelas(id, ..)) = x;
            assert!(r.contains(&format!("id=\"{id}\"")), "{id}");
        }
        assert!(hud.ubah(&h).is_empty());
        assert!(!hud.ubah(&HudData::default()).is_empty());
    }
}
