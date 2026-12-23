//! Perender Sayap Bara di atas WebGL2.
//!
//! Warna dihitung linear di shader, lalu langsung ditulis sebagai warna layar.
//! Kanal alfa kanvas bukan tembus pandang, melainkan kekuatan cahaya untuk bloom.
mod awan;
mod gl;
mod langit;
mod laut;
mod medan;
mod model;
mod pasca;
mod pelukis;
mod pohon;
mod rumah;
mod suasana;
mod tekstur;

pub use gl::{Gl, Hitung};
pub use model::{Jaring, Model};
pub use pelukis::{Adegan, Mutu, Pelukis};
pub use suasana::Suasana;
