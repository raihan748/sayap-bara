/// Lantai di bawah satu titik: tanah, permukaan laut, atau atap pulau melayang.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lantai {
    pub tinggi: f32,
    pub laut: bool,
    pub lahar: bool,
}

/// Tiang udara yang mengangkat naga.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArusNaik {
    pub x: f32,
    pub z: f32,
    pub jari: f32,
    pub bawah: f32,
    pub atas: f32,
    pub kuat: f32,
}

/// Benda tegak yang tidak bisa ditembus: rumah, menara, tiang.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Halangan {
    pub x: f32,
    pub z: f32,
    pub jari: f32,
    pub bawah: f32,
    pub atas: f32,
}

/// Lingkaran dunia. Di luarnya angin mendorong balik.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Batas {
    pub x: f32,
    pub z: f32,
    pub jari: f32,
}

pub trait Medan {
    /// Tinggi tanah, boleh negatif di dasar laut. Harus aman untuk titik mana pun.
    fn tanah(&self, x: f32, z: f32) -> f32;

    /// `y` adalah tinggi si penanya: atap yang jauh di atasnya bukan lantai.
    fn lantai(&self, x: f32, z: f32, y: f32) -> Lantai {
        let _ = y;
        let t = self.tanah(x, z);
        Lantai { tinggi: t.max(0.0), laut: t < 0.0, lahar: false }
    }

    fn arus_naik(&self) -> &[ArusNaik] {
        &[]
    }

    fn halangan(&self) -> &[Halangan] {
        &[]
    }

    /// Semua tempat penting di pulau ini.
    fn titik(&self) -> &[crate::isi::Titik] {
        &[]
    }

    /// Gerbang balapan ke-`nomor` berurutan, di udara.
    fn gerbang(&self, nomor: u8) -> &[glam::Vec3] {
        let _ = nomor;
        &[]
    }

    fn cari(&self, jenis: crate::isi::JenisTitik, nomor: u8) -> Option<crate::isi::Titik> {
        self.titik().iter().find(|t| t.jenis == jenis && t.nomor == nomor).copied()
    }

    fn batas(&self) -> Batas {
        Batas { x: 0.0, z: 0.0, jari: 3250.0 }
    }
}
