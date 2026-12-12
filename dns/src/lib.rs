//! The DNS protocol: creating and decoding packets from their byte structure.

mod types;
#[allow(clippy::wildcard_imports)]
pub use self::types::*;

mod strings;
pub use self::strings::Labels;

mod wire;
pub use self::wire::{MandatedLength, Wire, WireError};

pub mod record;
