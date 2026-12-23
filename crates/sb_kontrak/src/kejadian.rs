use glam::Vec3;

/// Hal yang terjadi di simulasi dan perlu ditanggapi suara, gambar, atau misi.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kejadian {
    Kepak(f32),
    Putar,
    Lelah,
    Mendarat,
    LepasLandas,
    TidakBisaMendarat(AlasanDarat),
    Benturan(f32),
    Cipratan(Vec3),
    TepiDunia,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlasanDarat {
    Laut,
    TerlaluTinggi,
    TerlaluMiring,
}
