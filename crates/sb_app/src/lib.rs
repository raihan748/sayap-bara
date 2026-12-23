use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn mulai() -> Result<(), JsValue> {
    let kanvas: web_sys::HtmlCanvasElement =
        web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("kanvas")).ok_or("kanvas tidak ada")?.dyn_into()?;
    let gl: web_sys::WebGl2RenderingContext = kanvas.get_context("webgl2")?.ok_or("WebGL2 tidak ada")?.dyn_into()?;
    gl.clear_color(0.95, 0.55, 0.25, 1.0);
    gl.clear(web_sys::WebGl2RenderingContext::COLOR_BUFFER_BIT);
    Ok(())
}
