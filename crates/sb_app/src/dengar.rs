//! Menyambungkan peristiwa browser ke `Kendali`.
use crate::kendali::{Alat, Kendali};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use web_sys::{EventTarget, KeyboardEvent, PointerEvent, Window};

thread_local! {
    pub static KENDALI: RefCell<Kendali> = RefCell::default();
    static ADA_GAMEPAD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Peristiwa bisa datang bersarang di dalam panggilan lain; yang seperti itu dilewati, bukan membuat macet.
pub fn dengan<T: Default>(f: impl FnOnce(&mut Kendali) -> T) -> T {
    KENDALI.with(|k| k.try_borrow_mut().map(|mut k| f(&mut k)).unwrap_or_default())
}

fn pada<E: JsCast + 'static>(t: &EventTarget, nama: &str, mut f: impl FnMut(E) + 'static) -> Result<(), JsValue> {
    let c = Closure::<dyn FnMut(web_sys::Event)>::new(move |e: web_sys::Event| {
        if let Ok(e) = e.dyn_into::<E>() {
            f(e);
        }
    });
    t.add_event_listener_with_callback(nama, c.as_ref().unchecked_ref())?;
    // hidup selama halaman hidup
    c.forget();
    Ok(())
}

pub fn pasang(w: &Window, kanvas: &web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
    if w.match_media("(pointer:coarse)")?.is_some_and(|m| m.matches()) {
        dengan(|k| k.alat = Alat::Sentuh);
    }
    let d = w.document().ok_or("tidak ada halaman")?;
    for turun in [true, false] {
        pada(w, if turun { "keydown" } else { "keyup" }, move |e: KeyboardEvent| {
            // pintasan browser seperti Ctrl+W tetap milik browser
            if turun && (e.ctrl_key() || e.meta_key() || e.alt_key()) {
                return;
            }
            // mengetik di kotak impor bukan perintah permainan
            if e.code() != "Escape" && e.target().is_some_and(|t| t.dyn_ref::<web_sys::Element>().is_some_and(|t| t.tag_name() == "TEXTAREA")) {
                return;
            }
            // Spasi di atas tombol menu tetap menekan tombol itu
            let di_tombol = e.target().and_then(|t| t.dyn_into::<web_sys::HtmlButtonElement>().ok()).is_some();
            if di_tombol && e.code() == "Space" {
                return;
            }
            if dengan(|k| k.kunci(&e.code(), turun, e.repeat())) && !di_tombol {
                e.prevent_default();
            }
        })?;
    }
    let sentuh = |e: &PointerEvent| e.pointer_type() != "mouse";
    let xy = |e: &PointerEvent| (e.client_x() as f32, e.client_y() as f32);
    let kv = kanvas.clone();
    pada(kanvas, "pointerdown", move |e: PointerEvent| {
        e.prevent_default();
        let _ = kv.set_pointer_capture(e.pointer_id());
        let (x, y) = xy(&e);
        dengan(|k| if sentuh(&e) { k.jari_turun(e.pointer_id(), x, y) } else { k.mouse_tombol(e.button(), true, x, y) });
    })?;
    pada(w, "pointermove", move |e: PointerEvent| {
        let (x, y) = xy(&e);
        dengan(|k| if sentuh(&e) { k.jari_geser(e.pointer_id(), x, y) } else { k.mouse_geser(x, y) });
    })?;
    for nama in ["pointerup", "pointercancel"] {
        pada(w, nama, move |e: PointerEvent| {
            let (x, y) = xy(&e);
            dengan(|k| if sentuh(&e) { k.jari_naik(e.pointer_id()) } else { k.mouse_tombol(e.button(), false, x, y) });
        })?;
    }
    pada(kanvas, "contextmenu", |e: web_sys::Event| e.prevent_default())?;
    pada(w, "blur", |_: web_sys::Event| dengan(Kendali::bersihkan))?;
    pada(&d, "visibilitychange", |_: web_sys::Event| {
        dengan(Kendali::bersihkan);
        crate::jembatan::simpan_sekarang();
    })?;
    pada(w, "pagehide", |_: web_sys::Event| crate::jembatan::simpan_sekarang())?;
    pada(w, "gamepadconnected", |_: web_sys::Event| ADA_GAMEPAD.set(true))?;
    pada(w, "gamepaddisconnected", |_: web_sys::Event| {
        ADA_GAMEPAD.set(false);
        dengan(Kendali::gamepad_lepas);
    })?;
    Ok(())
}

pub fn baca_gamepad(dt: f32) {
    if !ADA_GAMEPAD.get() {
        return;
    }
    let Some(daftar) = web_sys::window().and_then(|w| w.navigator().get_gamepads().ok()) else { return };
    let Some(g) = daftar.iter().find_map(|g| g.dyn_into::<web_sys::Gamepad>().ok().filter(|g| g.connected())) else { return };
    let sumbu: Vec<f32> = g.axes().iter().map(|v| v.as_f64().unwrap_or(0.0) as f32).collect();
    let mut tombol = 0;
    for (i, b) in g.buttons().iter().take(16).enumerate() {
        if b.dyn_into::<web_sys::GamepadButton>().is_ok_and(|b| b.pressed() || b.value() > 0.35) {
            tombol |= 1 << i;
        }
    }
    dengan(|k| k.gamepad(&sumbu, tombol, dt));
}
