//! Potongan HTML yang dipakai menu dan papan tempur.
use sb_kontrak::Unsur;

pub fn esc(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

pub fn nama_unsur(u: Unsur) -> &'static str {
    ["Api", "Es", "Angin", "Tanah", "Petir", "Air", "Cahaya", "Bayangan"][u as usize]
}
pub fn warna_unsur(u: Unsur) -> &'static str {
    ["#e8501c", "#9fe3f5", "#8fdcae", "#b9824a", "#ffe04a", "#4f9df0", "#fff0c0", "#a678d8"][u as usize]
}
/// Bentuk yang berbeda untuk tiap unsur, supaya tidak hanya mengandalkan warna.
pub fn bentuk_unsur(u: Unsur) -> &'static str {
    [
        "M12 2c5 6 8 9 8 13a8 7 0 0 1-16 0c0-3 2-5 4-6 0 2 1 3 2 3 2-3 1-7 2-10Z",
        "M12 1 15 9 23 12 15 15 12 23 9 15 1 12 9 9Z",
        "M3 5h13a4 4 0 0 1 0 8H3v-3h13a1 1 0 0 0 0-2H3ZM3 15h9a4 4 0 0 1 0 8H8v-3h4a1 1 0 0 0 0-2H3Z",
        "M12 3 23 21H1Z",
        "M14 1 4 14h7l-2 9 11-14h-7Z",
        "M2 6q5-5 10 0t10 0v5q-5 5-10 0t-10 0ZM2 15q5-5 10 0t10 0v5q-5 5-10 0t-10 0Z",
        "M12 6a6 6 0 1 1 0 12 6 6 0 0 1 0-12ZM11 0h2v4h-2ZM11 20h2v4h-2ZM0 11h4v2H0ZM20 11h4v2h-4Z",
        "M15 2a10 10 0 1 0 7 15A9 9 0 0 1 15 2Z",
    ][u as usize]
}

/// Satu petak dari lembar potret naga.
pub fn wajah(id: u8) -> String {
    format!(r#"<i class="ui-wajah" style="--k:{};--b:{}"></i>"#, id % 6, id / 6 % 4)
}

pub fn lambang(u: Unsur) -> String {
    let n = nama_unsur(u);
    format!(r#"<svg class="ui-lambang" viewBox="0 0 24 24" role="img" aria-label="{n}"><path fill="{}" d="{}"/></svg>"#, warna_unsur(u), bentuk_unsur(u))
}
