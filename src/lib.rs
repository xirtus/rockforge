// SPDX-License-Identifier: MPL-2.0
//! Standalone RockForge geology and the portable CaveForge SDF mesher.

mod rng;
mod rock_finish;
pub mod rock_forge;
pub mod rock_recipe;
#[path = "../source/crates/foreplay-core/src/sdf_caves.rs"]
pub mod sdf_caves;

pub use rock_finish::RockFinish;
pub use rock_forge::{RockArchetype, RockForgeConfig, RockForgeGenerator, cook_rock_recipe};
pub use rock_recipe::RockRecipe;

/// Stable identifiers carried in RockForge geometry for Foreplay materials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum ResponseCardId {
    Granite = 0,
    WetBasalt = 1,
    MuddyLoam = 5,
}

impl ResponseCardId {
    const fn as_u16(self) -> u16 {
        self as u16
    }
}
