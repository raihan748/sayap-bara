//! Lembar HTML di atas kanvas: angka terbang, tenaga sayap, petunjuk, dan tongkat sentuh.
use crate::kendali::{Alat, Kendali, Letak, Tombol};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, HtmlElement};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layar {
    Muat,
    Judul,
    Terbang,
    Jeda,
}

pub struct Keadaan<'a> {
    pub laju: f32,
    pub tinggi: f32,
    /// 0..1.
    pub tenaga: f32,
    pub lelah: bool,
    pub di_tanah: bool,
    pub petunjuk: &'a str,
}

pub struct Papan {
    badan: HtmlElement,
    laju: HtmlElement,
    tinggi: HtmlElement,
    tenaga: HtmlElement,
    petunjuk: HtmlElement,
    warta: HtmlElement,
    tongkat: HtmlElement,
    terbang: HtmlElement,
    tombol: Vec<(Tombol, HtmlElement, bool)>,
    lalu: (i32, i32, i32, bool, bool),
    alat: Option<Alat>,
    petunjuk_lalu: String,
    warta_lalu: String,
    warta_sisa: f32,
    tongkat_lalu: bool,
}

impl Papan {
    pub fn baru(d: &Document) -> Result<Self, JsValue> {
        let c = |id: &str| -> Result<HtmlElement, JsValue> { Ok(d.get_element_by_id(id).ok_or_else(|| JsValue::from(format!("unsur {id} tidak ada")))?.dyn_into()?) };
        let daftar = d.query_selector_all("[data-tombol]")?;
        let mut tombol = vec![];
        for i in 0..daftar.length() {
            if let Some(e) = daftar.get(i).and_then(|n| n.dyn_into::<HtmlElement>().ok())
                && let Some(t) = e.get_attribute("data-tombol").and_then(|n| Tombol::dari(&n))
            {
                tombol.push((t, e, false));
            }
        }
        Ok(Self {
            badan: d.body().ok_or("halaman kosong")?,
            laju: c("laju")?,
            tinggi: c("tinggi")?,
            tenaga: c("tenaga")?,
            petunjuk: c("petunjuk")?,
            warta: c("warta")?,
            tongkat: c("tongkat")?,
            terbang: c("terbang")?,
            tombol,
            lalu: (-1, -1, -1, false, false),
            alat: None,
            petunjuk_lalu: String::new(),
            warta_lalu: String::new(),
            warta_sisa: 0.0,
            tongkat_lalu: false,
        })
    }

    pub fn layar(&self, l: Layar) {
        let nama = match l {
            Layar::Muat => "muat",
            Layar::Judul => "judul",
            Layar::Terbang => "terbang",
            Layar::Jeda => "jeda",
        };
        let _ = self.badan.set_attribute("data-layar", nama);
        if matches!(l, Layar::Judul | Layar::Jeda) {
            self.terbang.set_text_content(Some(if l == Layar::Jeda { "Lanjut terbang" } else { "Terbang" }));
            let _ = self.terbang.focus();
        } else {
            let _ = self.terbang.blur();
        }
    }

    /// Tulisan di layar muat.
    pub fn kabar(&self, isi: &str) {
        if let Some(e) = self.badan.owner_document().and_then(|d| d.get_element_by_id("kabar")) {
            e.set_text_content(Some(isi));
        }
    }

    pub fn setelan(&self, s: &sb_kontrak::simpan::Setelan) {
        for (nama, on) in [("teks-besar", s.teks_besar), ("pola-unsur", s.pola_unsur), ("kurangi-kilat", s.kurangi_kilat)] {
            let _ = self.badan.class_list().toggle_with_force(nama, on);
        }
    }

    pub fn bangun(&self, kemajuan: f32) {
        let _ = self.badan.style().set_property("--bangun", &format!("{kemajuan:.3}"));
    }

    /// Baca letak tombol dari CSS, supaya ukuran dan tempatnya hanya diatur di satu berkas.
    pub fn letak(&self, k: &mut Kendali, w: f32, h: f32) {
        k.layar = (w, h);
        k.letak = self
            .tombol
            .iter()
            .filter_map(|(t, e, _)| {
                let r = e.get_bounding_client_rect();
                (r.width() > 0.0).then(|| Letak { tombol: *t, x: (r.x() + r.width() / 2.0) as f32, y: (r.y() + r.height() / 2.0) as f32, jari: (r.width() / 2.0) as f32 })
            })
            .collect();
    }

    pub fn warta(&mut self, isi: &str) {
        if self.warta_lalu != isi {
            self.warta.set_text_content(Some(isi));
            self.warta_lalu = isi.into();
        }
        let _ = self.warta.class_list().add_1("ada");
        // kalimat panjang diberi waktu baca lebih lama
        self.warta_sisa = (isi.chars().count() as f32 * 0.06).clamp(3.2, 6.5);
    }

    pub fn perbarui(&mut self, dt: f32, k: &Kendali, s: &Keadaan) {
        // hanya sentuh halaman saat ada yang berubah
        let kini = ((s.laju * 3.6).round() as i32, s.tinggi.max(0.0).round() as i32, (s.tenaga * 200.0).round() as i32, s.lelah, s.di_tanah);
        if kini.0 != self.lalu.0 {
            self.laju.set_text_content(Some(&kini.0.to_string()));
        }
        if kini.1 != self.lalu.1 {
            self.tinggi.set_text_content(Some(&kini.1.to_string()));
        }
        if kini.2 != self.lalu.2 {
            let _ = self.tenaga.style().set_property("--isi", &format!("{:.3}", s.tenaga));
        }
        if kini.3 != self.lalu.3 {
            let _ = self.tenaga.class_list().toggle_with_force("lelah", s.lelah);
        }
        if kini.4 != self.lalu.4 {
            let _ = self.badan.class_list().toggle_with_force("di-tanah", s.di_tanah);
        }
        self.lalu = kini;
        if self.alat != Some(k.alat) {
            self.alat = Some(k.alat);
            let _ = self.badan.set_attribute("data-alat", match k.alat {
                Alat::PapanKetik => "papan-ketik",
                Alat::Sentuh => "sentuh",
                Alat::Gamepad => "gamepad",
            });
        }
        if self.petunjuk_lalu != s.petunjuk {
            self.petunjuk.set_text_content(Some(s.petunjuk));
            self.petunjuk_lalu = s.petunjuk.into();
        }
        if self.warta_sisa > 0.0 {
            self.warta_sisa -= dt;
            if self.warta_sisa <= 0.0 {
                let _ = self.warta.class_list().remove_1("ada");
            }
        }
        for (t, e, lalu) in &mut self.tombol {
            let on = k.tombol_ditekan(*t);
            if on != *lalu {
                let _ = e.class_list().toggle_with_force("ditekan", on);
                *lalu = on;
            }
        }
        let g = self.tongkat.style();
        if let Some(([x, y], [dx, dy])) = k.tongkat() {
            let _ = g.set_property("left", &format!("{x:.0}px"));
            let _ = g.set_property("top", &format!("{y:.0}px"));
            let _ = g.set_property("--geser", &format!("{:.0}px,{:.0}px", dx * 38.0, dy * 38.0));
            self.tongkat_lalu = true;
        } else if self.tongkat_lalu {
            for p in ["left", "top", "--geser"] {
                let _ = g.remove_property(p);
            }
            self.tongkat_lalu = false;
        }
    }
}
