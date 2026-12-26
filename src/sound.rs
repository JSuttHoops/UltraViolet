//! Each cue fits in one short burst of the VioletOS stereo output stream.
//! The build host renders the mechanical sounds. No sample decoding on the phone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    Shutter,
    Canister,
    Detent,
}
impl Cue {
    pub fn pcm(self) -> &'static [u8] {
        match self {
            Self::Shutter => include_bytes!(concat!(env!("OUT_DIR"), "/shutter.pcm")),
            Self::Canister => include_bytes!(concat!(env!("OUT_DIR"), "/canister.pcm")),
            Self::Detent => include_bytes!(concat!(env!("OUT_DIR"), "/detent.pcm")),
        }
    }
}
