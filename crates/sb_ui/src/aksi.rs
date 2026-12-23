use sb_kontrak::ui::AksiUi;

/// Isi atribut `data-aksi`, contoh `beli-pusaka:3`.
pub fn baca_aksi(teks: &str) -> Option<AksiUi> {
    (teks == "tutup").then_some(AksiUi::Tutup)
}
