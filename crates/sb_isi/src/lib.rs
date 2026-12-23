//! Data isi permainan, tanpa logika. Bentuknya di `sb_kontrak::isi`.
pub mod aturan;
mod bos;
mod misi;
mod musuh;
mod naga;
mod niaga;
mod pulau;
mod ulti;

pub use bos::BOS;
pub use misi::MISI;
pub use musuh::MUSUH;
pub use naga::NAGA;
pub use niaga::{BANGUNAN, KARTU, PUSAKA};
pub use pulau::PULAU;
use sb_kontrak::isi::*;
pub use ulti::ULTI;

pub fn naga(id: u8) -> &'static DataNaga {
    &NAGA[(id as usize).min(NAGA.len() - 1)]
}
pub fn ulti(id: u8) -> &'static DataUlti {
    &ULTI[(id as usize).min(ULTI.len() - 1)]
}
pub fn musuh(j: JenisMusuh) -> &'static DataMusuh {
    &MUSUH[(j as usize).min(MUSUH.len() - 1)]
}
pub fn bos(id: u8) -> &'static DataBos {
    &BOS[(id as usize).min(BOS.len() - 1)]
}
pub fn misi(id: u8) -> &'static DataMisi {
    &MISI[(id as usize).min(MISI.len() - 1)]
}
pub fn pulau(id: u8) -> &'static DataPulau {
    &PULAU[(id as usize).min(PULAU.len() - 1)]
}
