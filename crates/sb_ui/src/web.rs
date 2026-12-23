use crate::aksi::baca_aksi;
use crate::halaman::html;
use crate::hud::{Hud, Ubah, rangka};
use sb_kontrak::Simpanan;
use sb_kontrak::ui::{AksiUi, HudData, LayarUi};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, Event, HtmlElement, HtmlTextAreaElement};

const GAYA: &str = include_str!("../../../web/antarmuka.css");

pub struct Ui {
    d: Document,
    lapis: Element,
    menu: Element,
    unsur: HashMap<&'static str, HtmlElement>,
    hud: Hud,
    antre: Rc<RefCell<Vec<AksiUi>>>,
    _klik: Closure<dyn FnMut(Event)>,
    html_lalu: String,
    layar_lalu: LayarUi,
}

fn teks_simpanan(d: &Document) -> Option<HtmlTextAreaElement> {
    d.get_element_by_id("ui-simpanan")?.dyn_into().ok()
}

impl Ui {
    /// Membuat unsur HTML-nya sendiri di dalam `#lapis`.
    pub fn baru(d: &Document) -> Result<Self, JsValue> {
        let lapis = match d.get_element_by_id("lapis") {
            Some(l) => l,
            None => {
                let l = d.create_element("div")?;
                l.set_id("lapis");
                d.body().ok_or("halaman kosong")?.append_child(&l)?;
                l
            }
        };
        lapis.set_inner_html(&format!(r#"<style>{GAYA}</style>{}<div id="ui-menu" class="ui-menu" hidden></div>"#, rangka()));
        let menu = d.get_element_by_id("ui-menu").ok_or("menu tidak terpasang")?;
        let antre = Rc::new(RefCell::new(vec![]));
        let (masuk, dok) = (antre.clone(), d.clone());
        let klik = Closure::<dyn FnMut(Event)>::new(move |e: Event| {
            let Some(t) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
            let Ok(Some(t)) = t.closest("[data-aksi]") else { return };
            let Some(mut a) = t.get_attribute("data-aksi").and_then(|a| baca_aksi(&a)) else { return };
            if let AksiUi::Impor(isi) = &mut a {
                *isi = teks_simpanan(&dok).map(|t| t.value()).unwrap_or_default();
                if isi.trim().is_empty() {
                    return;
                }
            }
            masuk.borrow_mut().push(a);
        });
        lapis.add_event_listener_with_callback("click", klik.as_ref().unchecked_ref())?;
        Ok(Self { d: d.clone(), lapis, menu, unsur: HashMap::new(), hud: Hud::default(), antre, _klik: klik, html_lalu: String::new(), layar_lalu: LayarUi::Tidak })
    }

    /// Tiap bingkai. Hanya menyentuh DOM bila nilainya berubah.
    pub fn hud(&mut self, h: &HudData) {
        for u in self.hud.ubah(h) {
            let (Ubah::Tampak(id, _) | Ubah::Teks(id, _) | Ubah::Html(id, _) | Ubah::Gaya(id, ..) | Ubah::Kelas(id, ..)) = &u;
            let id: &'static str = id;
            if !self.unsur.contains_key(id) {
                let Some(e) = self.d.get_element_by_id(id).and_then(|e| e.dyn_into::<HtmlElement>().ok()) else { continue };
                self.unsur.insert(id, e);
            }
            let Some(e) = self.unsur.get(id) else { continue };
            match u {
                Ubah::Tampak(_, v) => {
                    let _ = e.toggle_attribute_with_force("hidden", !v);
                }
                Ubah::Teks(_, v) => e.set_text_content(Some(&v)),
                Ubah::Html(_, v) => e.set_inner_html(&v),
                Ubah::Gaya(_, s, v) => {
                    let _ = e.style().set_property(s, &v);
                }
                Ubah::Kelas(_, k, v) => {
                    let _ = e.class_list().toggle_with_force(k, v);
                }
            }
        }
    }

    /// Tampilkan satu layar menu; dipanggil lagi saat simpanan berubah.
    pub fn tampilkan(&mut self, l: &LayarUi, s: &Simpanan, misi: Option<u8>, detik_dinding: f64) {
        if let Some(b) = self.d.body() {
            let _ = b.class_list().toggle_with_force("teks-besar", s.setelan.teks_besar);
        }
        let _ = self.lapis.class_list().toggle_with_force("ui-pola", s.setelan.pola_unsur);
        let _ = self.lapis.class_list().toggle_with_force("ui-menu-buka", *l != LayarUi::Tidak);
        let h = html(l, s, misi, detik_dinding);
        if h == self.html_lalu {
            return;
        }
        let sama = std::mem::discriminant(l) == std::mem::discriminant(&self.layar_lalu);
        let gulir = self.menu.query_selector(".ui-isi").ok().flatten().map_or(0, |e| e.scroll_top());
        let isian = teks_simpanan(&self.d).map(|t| t.value());
        // tombol yang tadi ditekan tetap mendapat fokus sesudah menu digambar ulang
        let fokus: Vec<String> = self.menu.query_selector_all("[data-aksi]").ok().map_or(vec![], |n| {
            let aktif = self.d.active_element();
            (0..n.length()).filter(|i| n.get(*i).zip(aktif.as_ref()).is_some_and(|(x, a)| a.is_same_node(Some(&x)))).map(|i| i.to_string()).collect()
        });
        self.menu.set_inner_html(&h);
        let _ = self.menu.toggle_attribute_with_force("hidden", h.is_empty());
        if sama {
            if let Ok(Some(e)) = self.menu.query_selector(".ui-isi") {
                e.set_scroll_top(gulir);
            }
            if let Some((t, v)) = teks_simpanan(&self.d).zip(isian) {
                t.set_value(&v);
            }
        }
        let lama = fokus.first().and_then(|i| i.parse::<u32>().ok()).filter(|_| sama);
        let tuju = lama
            .and_then(|i| self.menu.query_selector_all("[data-aksi]").ok()?.get(i)?.dyn_into::<HtmlElement>().ok())
            .or_else(|| self.menu.query_selector("[aria-current=page],.ui-isi button:not([disabled])").ok().flatten()?.dyn_into().ok());
        if let Some(e) = tuju {
            let _ = e.focus();
        }
        self.html_lalu = h;
        self.layar_lalu = l.clone();
    }

    /// Taruh teks simpanan hasil ekspor di kotak Setelan supaya bisa disalin.
    pub fn isi_ekspor(&mut self, teks: &str) {
        if let Some(t) = teks_simpanan(&self.d) {
            t.set_value(teks);
            t.select();
        }
    }

    /// Aksi yang ditekan sejak pemanggilan terakhir.
    pub fn ambil(&mut self) -> Vec<AksiUi> {
        std::mem::take(&mut *self.antre.borrow_mut())
    }
}
