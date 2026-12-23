//! Fungsi yang dipanggil dari `web/mulai.js`.
use crate::permainan::Permainan;
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    static MAIN: RefCell<Option<Permainan>> = const { RefCell::new(None) };
}

/// Dipanggil `web/mulai.js` setelah modul termuat.
#[wasm_bindgen]
pub fn mulai() -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(|i| web_sys::console::error_1(&i.to_string().into())));
    let p = Permainan::baru()?;
    MAIN.with(|m| *m.borrow_mut() = Some(p));
    putar();
    Ok(())
}

/// Tulis simpanan saat halaman disembunyikan atau ditutup.
pub(crate) fn simpan_sekarang() {
    MAIN.with(|m| {
        if let Ok(mut m) = m.try_borrow_mut() && let Some(p) = m.as_mut() {
            p.simpan();
        }
    });
}

fn putar() {
    let f = Closure::once_into_js(|t: f64| {
        let lanjut = MAIN.with(|m| m.borrow_mut().as_mut().is_some_and(|p| p.bingkai(t)));
        if lanjut {
            putar();
        }
    });
    if let Some(w) = web_sys::window() {
        let _ = w.request_animation_frame(f.unchecked_ref());
    }
}

fn dengan<T>(f: impl FnOnce(&mut Permainan) -> Result<T, String>) -> Result<T, JsValue> {
    MAIN.with(|m| m.borrow_mut().as_mut().ok_or_else(|| "belum siap".to_string()).and_then(f)).map_err(Into::into)
}

#[wasm_bindgen]
pub fn pasang_model(nama: &str, isi: &[u8]) -> Result<(), JsValue> {
    dengan(|p| p.pasang_model(nama, isi))
}

#[wasm_bindgen]
pub fn pasang_gambar(nama: &str, gambar: &web_sys::ImageBitmap) -> Result<(), JsValue> {
    dengan(|p| p.pasang_gambar(nama, gambar))
}

/// Menyusun pulau sepotong demi sepotong, dipanggil berulang sampai benar.
#[wasm_bindgen]
pub fn susun() -> Result<bool, JsValue> {
    dengan(|p| p.susun())
}

/// Semua model sudah terpasang; layar judul muncul begitu pulaunya juga jadi.
#[wasm_bindgen]
pub fn siap() -> Result<(), JsValue> {
    dengan(|p| {
        p.lengkap = true;
        Ok(())
    })
}

/// Tombol utama di layar judul dan jeda.
#[wasm_bindgen]
pub fn terbang() -> Result<(), JsValue> {
    dengan(|p| {
        p.terbang();
        Ok(())
    })
}

/// Mengukur satu adegan dengan menunggu GPU selesai di tiap bingkai. Jawabannya JSON.
#[wasm_bindgen]
pub fn sb_ukur(adegan: &str, mutu: u32, w: u32, h: u32, banyak: u32) -> String {
    MAIN.with(|m| match m.borrow_mut().as_mut() {
        Some(p) => p.ukur(adegan, mutu, w, h, banyak).unwrap_or_else(|e| format!("{{\"galat\":{e:?}}}")),
        None => "{\"galat\":\"belum siap\"}".into(),
    })
}

/// Memajukan permainan sekian bingkai 60 Hz tanpa menunggu layar, untuk uji. Jawabannya keadaan naga dalam JSON.
#[wasm_bindgen]
pub fn sb_maju(bingkai: u32) -> String {
    MAIN.with(|m| match m.borrow_mut().as_mut() {
        Some(p) => p.maju(bingkai.min(7200)),
        None => String::new(),
    })
}

/// Perintah uji: `musuh:3`, `bos:0`, `ulti:5`, `pulau:2`, `naga:4`, `buka` atau isi `data-aksi` mana pun.
#[wasm_bindgen]
pub fn sb_uji(perintah: &str) -> String {
    MAIN.with(|m| match m.borrow_mut().as_mut() {
        Some(p) => p.uji(perintah),
        None => "belum siap".into(),
    })
}

/// Melewati bagian gambar tertentu, untuk mencari yang mahal.
#[wasm_bindgen]
pub fn sb_lewati(bagian: u32) {
    MAIN.with(|m| {
        if let Some(p) = m.borrow_mut().as_mut() {
            p.lewati(bagian);
        }
    });
}

/// Isi meter pamungkas untuk adegan uji, 0..1.
#[wasm_bindgen]
pub fn sb_daya(isi: f32) {
    MAIN.with(|m| {
        if let Some(p) = m.borrow_mut().as_mut() {
            p.daya_uji = Some(isi.clamp(0.0, 1.0));
        }
    });
}

/// Menyiapkan satu adegan diam pada jam tertentu lalu menggambarnya sekali.
#[wasm_bindgen]
pub fn sb_potret(adegan: &str, jam: f32) -> String {
    MAIN.with(|m| match m.borrow_mut().as_mut() {
        Some(p) => p.potret(adegan, jam).err().unwrap_or_default(),
        None => "belum siap".into(),
    })
}

/// Satu bingkai film, lihat `film.rs`.
#[wasm_bindgen]
pub fn sb_film(kamera: &[f32], naga: &[f32], gambar: &[f32], dt: f32, hidup: bool) -> Result<Vec<f32>, JsValue> {
    dengan(|p| p.film(kamera, naga, gambar, dt, hidup))
}

#[wasm_bindgen]
pub fn sb_film_siap(w: u32, h: u32, mutu: u32) {
    let _ = dengan(|p| {
        p.siapkan_film(w, h, mutu);
        Ok(())
    });
}

/// Letak satu titik penting: x, y, z, tinggi tanah. Kosong kalau tidak ada.
#[wasm_bindgen]
pub fn sb_letak(jenis: u8, nomor: u8) -> Vec<f32> {
    dengan(|p| Ok(p.letak(jenis, nomor))).unwrap_or_default()
}

#[wasm_bindgen]
pub fn sb_tanah(x: f32, z: f32) -> f32 {
    dengan(|p| Ok(p.tanah(x, z))).unwrap_or(0.0)
}
