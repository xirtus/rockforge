// SPDX-License-Identifier: MPL-2.0
//! Portable authoring overrides for RockForge surface and dielectric materials.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RockFinish {
    pub polish: f32,
    pub roughness: Option<f32>,
    pub ior: Option<f32>,
    pub transmission: Option<f32>,
    pub thickness_m: Option<f32>,
    pub attenuation_distance_m: Option<f32>,
    pub attenuation_color: Option<[f32; 3]>,
    pub dispersion: Option<f32>,
    pub scattering: Option<f32>,
}

impl RockFinish {
    pub fn validate(&self) -> Result<(), String> {
        for (name, value, range) in [
            ("polish", Some(self.polish), 0.0..=1.0),
            ("roughness", self.roughness, 0.0..=1.0),
            ("ior", self.ior, 1.0..=4.0),
            ("transmission", self.transmission, 0.0..=1.0),
            ("thickness_m", self.thickness_m, 0.000_001..=1000.0),
            (
                "attenuation_distance_m",
                self.attenuation_distance_m,
                0.000_001..=1000.0,
            ),
            ("dispersion", self.dispersion, 0.0..=1.0),
            ("scattering", self.scattering, 0.0..=1.0),
        ] {
            if value.is_some_and(|value| !range.contains(&value)) {
                return Err(format!("rock finish {name} must be in {range:?}"));
            }
        }
        if self
            .attenuation_color
            .is_some_and(|color| color.into_iter().any(|v| !(0.0..=1.0).contains(&v)))
        {
            return Err(
                "rock finish attenuation color needs three linear components in [0, 1]".into(),
            );
        }
        Ok(())
    }
}
