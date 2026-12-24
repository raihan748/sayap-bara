//! Perender Sayap Bara di atas WebGL2.
//!
//! Warna dihitung linear di shader, lalu langsung ditulis sebagai warna layar.
//! Kanal alfa kanvas bukan tembus pandang, melainkan kekuatan cahaya untuk bloom.
mod awan;
mod cahaya;
mod corak;
mod gerak;
mod gl;
mod langit;
mod laut;
mod medan;
mod model;
mod musuh;
mod naga;
mod pasca;
mod pelukis;
mod pohon;
mod rumah;
mod sosok;
mod suasana;
mod tekstur;
mod tokoh;
mod vfx;

pub use cahaya::Pelita;
pub use gl::{Gl, Hitung};
pub use gerak::Gerak;
pub use model::{Jaring, Klip, Model, Tulang};
pub use pelukis::{Adegan, Mutu, Pelukis};
pub use suasana::Suasana;
pub use tokoh::pose;
