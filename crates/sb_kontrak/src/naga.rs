use glam::{Quat, Vec3};

/// Watak terbang seekor naga. 1.0 berarti sama dengan Bara.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SifatNaga {
    pub laju: f32,
    pub belok: f32,
    pub angkat: f32,
    pub stamina: f32,
    pub nyawa: f32,
}

impl SifatNaga {
    pub const BARA: Self = Self { laju: 1.0, belok: 1.0, angkat: 1.0, stamina: 1.0, nyawa: 1.0 };
}

/// Isyarat tubuh dari simulasi. Penggambar yang menerjemahkannya ke tulang.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PoseNaga {
    /// Tenaga kepakan 0..1,6.
    pub kepak: f32,
    /// Sayap terlipat menukik 0..1.
    pub tukik: f32,
    /// -1 kanan .. 1 kiri.
    pub belok: f32,
    /// -1 turun .. 1 naik.
    pub naik: f32,
    pub di_tanah: bool,
    pub laju: f32,
    /// Mengembang untuk mendarat 0..1.
    pub kembang: f32,
    /// Beban gaya saat bermanuver.
    pub beban: f32,
    pub rahang: f32,
    /// Arah pandang kepala: geleng, angguk.
    pub lihat: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeadaanNaga {
    pub pos: Vec3,
    pub putaran: Quat,
    pub kecepatan: Vec3,
    pub pose: PoseNaga,
    /// Isi meter pamungkas 0..1; batiknya menyala mengikuti ini.
    pub daya: f32,
}
