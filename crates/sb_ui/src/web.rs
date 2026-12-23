use sb_kontrak::Simpanan;
use sb_kontrak::ui::{AksiUi, HudData, LayarUi};
use wasm_bindgen::JsValue;

pub struct Ui {}

impl Ui {
    /// Membuat unsur HTML-nya sendiri di dalam `#lapis`.
    pub fn baru(_d: &web_sys::Document) -> Result<Self, JsValue> {
        Ok(Self {})
    }
    /// Tiap bingkai. Hanya menyentuh DOM bila nilainya berubah.
    pub fn hud(&mut self, _h: &HudData) {}
    /// Tampilkan satu layar menu; dipanggil lagi saat simpanan berubah.
    pub fn tampilkan(&mut self, _l: &LayarUi, _s: &Simpanan, _misi: Option<u8>, _detik_dinding: f64) {}
    /// Aksi yang ditekan sejak pemanggilan terakhir.
    pub fn ambil(&mut self) -> Vec<AksiUi> {
        vec![]
    }
}
