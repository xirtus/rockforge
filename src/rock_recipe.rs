// SPDX-License-Identifier: MPL-2.0
//! Saved RockForge authoring intent. Geometry, collision and material bakes are derived.

use serde::{Deserialize, Serialize};

use crate::RockFinish;

pub const ROCK_RECIPE_VERSION: u32 = 1;
pub const ROCK_RECIPE_CLASS: &str = "RockForgeNode";
pub const ROCK_RECIPE_PROPERTY: &str = "rock_recipe";
pub const MAX_ROCK_WEATHERING_LAYERS: usize = 16;
pub const MAX_ROCK_ATTRIBUTE_SPLATS: usize = 4;
pub const MAX_ROCK_PASSAGES: usize = 16;
pub const MAX_ROCK_PASSAGE_WAYPOINTS: usize = 64;

macro_rules! rock_choices {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $key:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum $name {
            $(#[serde(rename = $key)] $variant),+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub const fn key(self) -> &'static str {
                match self { $(Self::$variant => $key),+ }
            }

            pub fn from_key(key: &str) -> Option<Self> {
                match key {
                    $($key => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

rock_choices! {
    /// Formation rules and default material family.
    RockFormation {
        ColumnarBasalt => "columnar_basalt",
        SlateSlabs => "slate_slabs",
        BlockyGranite => "blocky_granite",
        LayeredSandstone => "layered_sandstone",
        RiverCobble => "river_cobble",
        Shale => "shale",
        Gneiss => "gneiss",
        Limestone => "limestone",
        CrushedGravel => "crushed_gravel",
        Jade => "jade",
        Ruby => "ruby",
        Emerald => "emerald",
        Diamond => "diamond",
        Ice => "ice",
        Quartz => "quartz",
    }
}

rock_choices! {
    RockOutput {
        SingleStone => "single_stone",
        FractureKit => "fracture_kit",
        GravelPatch => "gravel_patch",
        Cliff => "cliff",
        Mountain => "mountain",
        Cave => "cave",
        Tunnel => "tunnel",
        RawCrystal => "raw_crystal",
        CutGem => "cut_gem",
    }
}

rock_choices! {
    /// Overall form for loose rocks and freestanding formations.
    RockSilhouette {
        Natural => "natural",
        LayeredStack => "layered_stack",
        UprightShard => "upright_shard",
        JointBlock => "joint_block",
        FlatCobble => "flat_cobble",
        CliffKit => "cliff_kit",
        LayeredArch => "layered_arch",
        TalusOutcrop => "talus_outcrop",
        BlockWall => "block_wall",
        RakedSlabs => "raked_slabs",
        ShardCluster => "shard_cluster",
        RockWindow => "rock_window",
    }
}

impl Default for RockSilhouette {
    fn default() -> Self {
        Self::Natural
    }
}

rock_choices! {
    RockWeatheringKind {
        WindAbrasion => "wind_abrasion",
        RiverAbrasion => "river_abrasion",
        Hydraulic => "hydraulic",
        FreezeThaw => "freeze_thaw",
        Dissolution => "dissolution",
        Salt => "salt",
        Oxidation => "oxidation",
        Lichen => "lichen",
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RockWeathering {
    pub kind: RockWeatheringKind,
    pub intensity: f32,
    pub feature_scale_m: f32,
    pub azimuth_deg: f32,
    pub elevation_deg: f32,
    /// Optional local height limits in metres. None affects the whole rock.
    pub height_range_m: Option<[f32; 2]>,
}

impl Default for RockWeathering {
    fn default() -> Self {
        Self {
            kind: RockWeatheringKind::WindAbrasion,
            intensity: 0.35,
            feature_scale_m: 0.25,
            azimuth_deg: 0.0,
            elevation_deg: 0.0,
            height_range_m: None,
        }
    }
}

rock_choices! {
    /// MatSynth attribute raised toward full coverage inside a Gaussian field.
    RockSplatTarget {
        Moisture => "moisture",
        Oxidation => "oxidation",
        Lichen => "lichen",
        Salt => "salt",
    }
}

/// Axis-aligned Gaussian in the recipe's local frame, in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RockAttributeSplat {
    pub target: RockSplatTarget,
    pub center_m: [f32; 3],
    pub sigma_m: [f32; 3],
    pub strength: f32,
}

impl RockAttributeSplat {
    fn validate(&self) -> Result<(), String> {
        bounded("splat strength", self.strength, 0.0, 1.0)?;
        for coordinate in self.center_m {
            bounded("splat centre", coordinate, -1000.0, 1000.0)?;
        }
        for axis in self.sigma_m {
            bounded("splat sigma", axis, 0.001, 1000.0)?;
        }
        Ok(())
    }
}

/// Local-space floor waypoints and protected clearances for a cave or tunnel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RockPassageSpec {
    pub waypoints_m: Vec<[f32; 3]>,
    pub half_width_m: f32,
    pub headroom_m: f32,
    pub vault_rise_m: f32,
    pub flat_floor_allowance_m: f32,
}

impl RockPassageSpec {
    fn validate(&self) -> Result<(), String> {
        if !(2..=MAX_ROCK_PASSAGE_WAYPOINTS).contains(&self.waypoints_m.len()) {
            return Err("a RockForge passage must have 2–64 floor waypoints".into());
        }
        for &coordinate in self.waypoints_m.iter().flatten() {
            bounded("passage waypoint", coordinate, -1_000_000.0, 1_000_000.0)?;
        }
        if self.waypoints_m.windows(2).any(|pair| {
            (pair[1][0] - pair[0][0]).powi(2) + (pair[1][2] - pair[0][2]).powi(2) < 1e-4
        }) {
            return Err(
                "successive passage waypoints must differ horizontally by at least one centimetre"
                    .into(),
            );
        }
        bounded("passage half width", self.half_width_m, 0.10, 100.0)?;
        bounded("passage headroom", self.headroom_m, 0.10, 100.0)?;
        bounded("passage vault rise", self.vault_rise_m, 0.0, 50.0)?;
        bounded(
            "passage floor allowance",
            self.flat_floor_allowance_m,
            0.0,
            2.0,
        )
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RockStructure {
    pub joint_azimuth_deg: f32,
    pub joint_dip_deg: f32,
    pub column_tilt_deg: f32,
    pub column_width_m: Option<f32>,
    pub fold_amplitude_m: Option<f32>,
    /// Peak recess depth on natural passages and the associated live rock surface.
    pub surface_relief_m: Option<f32>,
    /// Maximum depth of coherent bedding ledges and joint recesses.
    pub face_detail_m: Option<f32>,
    /// Density of support-sampled cave breakdown and embedded chips.
    pub embedded_dressing: Option<f32>,
    /// Maximum scale of support-sampled entrance ledges. Zero omits the ledges.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portal_ledge_m: Option<f32>,
    /// Cut joint grooves and pack fine gravel into the entrance beds.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub fractured_portals: bool,
    /// Strength of sharp bedding lips and narrow seams on layered cave faces.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rib_definition: Option<f32>,
    /// Use asymmetric natural passage profiles and soft chamber junctions.
    pub natural_passage: bool,
    pub fault_throw_m: f32,
    pub facet_count: Option<u8>,
    pub crown_fraction: f32,
}

impl Default for RockStructure {
    fn default() -> Self {
        Self {
            joint_azimuth_deg: 0.0,
            joint_dip_deg: 0.0,
            column_tilt_deg: 0.0,
            column_width_m: None,
            fold_amplitude_m: None,
            surface_relief_m: None,
            face_detail_m: None,
            embedded_dressing: None,
            portal_ledge_m: None,
            fractured_portals: false,
            rib_definition: None,
            natural_passage: false,
            fault_throw_m: 0.0,
            facet_count: None,
            crown_fraction: 0.5,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RockRecipe {
    pub version: u32,
    pub seed: u64,
    /// A locked shape seed overrides the general seed when surface variation is rerolled.
    pub shape_seed: Option<u64>,
    /// A locked weathering seed keeps the exposure pattern when the shape is rerolled.
    pub weathering_seed: Option<u64>,
    pub formation: RockFormation,
    pub output: RockOutput,
    pub silhouette: RockSilhouette,
    pub diameter_m: f32,
    pub height_m: f32,
    pub subdivisions: u8,
    /// Position of the local origin in the shared formation frame, in metres.
    pub geology_origin_m: [f32; 3],
    pub bedding_strike_deg: f32,
    pub bedding_dip_deg: f32,
    pub strata_spacing_m: Option<f32>,
    pub fracture_count: Option<u8>,
    pub roundness: Option<f32>,
    pub structure: RockStructure,
    pub weathering: Vec<RockWeathering>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub attribute_splats: Vec<RockAttributeSplat>,
    /// Empty uses the preview specimen's default passage.
    pub passages: Vec<RockPassageSpec>,
    pub material_id: String,
    pub finish: RockFinish,
}

impl Default for RockRecipe {
    fn default() -> Self {
        Self {
            version: ROCK_RECIPE_VERSION,
            seed: 1,
            shape_seed: None,
            weathering_seed: None,
            formation: RockFormation::LayeredSandstone,
            output: RockOutput::SingleStone,
            silhouette: RockSilhouette::Natural,
            diameter_m: 2.4,
            height_m: 1.4,
            subdivisions: 12,
            geology_origin_m: [0.0; 3],
            bedding_strike_deg: 35.0,
            bedding_dip_deg: 14.0,
            strata_spacing_m: None,
            fracture_count: None,
            roundness: None,
            structure: RockStructure::default(),
            weathering: Vec::new(),
            attribute_splats: Vec::new(),
            passages: Vec::new(),
            material_id: "rockforge/auto".into(),
            finish: RockFinish::default(),
        }
    }
}

impl RockRecipe {
    pub fn preset(formation: RockFormation, diameter_m: f32, height_m: f32, seed: u64) -> Self {
        Self {
            formation,
            diameter_m,
            height_m,
            seed,
            ..Self::default()
        }
    }

    pub fn silhouette_preset(silhouette: RockSilhouette, seed: u64) -> Self {
        use RockFormation as Formation;
        use RockSilhouette as Shape;

        let (formation, diameter, height) = match silhouette {
            Shape::Natural => (Formation::LayeredSandstone, 2.4, 1.4),
            Shape::LayeredStack => (Formation::LayeredSandstone, 2.7, 1.25),
            Shape::UprightShard => (Formation::SlateSlabs, 1.3, 2.9),
            Shape::JointBlock => (Formation::BlockyGranite, 1.85, 1.25),
            Shape::FlatCobble => (Formation::RiverCobble, 1.45, 0.62),
            Shape::CliffKit => (Formation::BlockyGranite, 5.5, 4.4),
            Shape::LayeredArch => (Formation::LayeredSandstone, 7.6, 4.7),
            Shape::TalusOutcrop => (Formation::SlateSlabs, 4.6, 3.2),
            Shape::BlockWall => (Formation::BlockyGranite, 5.4, 3.6),
            Shape::RakedSlabs => (Formation::SlateSlabs, 3.6, 2.0),
            Shape::ShardCluster => (Formation::Gneiss, 3.8, 3.4),
            Shape::RockWindow => (Formation::Limestone, 3.5, 5.1),
        };
        Self {
            silhouette,
            ..Self::preset(formation, diameter, height, seed)
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.version != ROCK_RECIPE_VERSION {
            return Err(format!(
                "unsupported RockForge recipe version {}",
                self.version
            ));
        }
        bounded("diameter_m", self.diameter_m, 0.02, 1000.0)?;
        bounded("height_m", self.height_m, 0.01, 500.0)?;
        if !(2..=48).contains(&self.subdivisions) || !self.subdivisions.is_multiple_of(2) {
            return Err("subdivisions must be even and between 2 and 48".into());
        }
        for coord in self.geology_origin_m {
            bounded("geology_origin_m", coord, -1_000_000.0, 1_000_000.0)?;
        }
        bounded("bedding_strike_deg", self.bedding_strike_deg, -360.0, 360.0)?;
        bounded("bedding_dip_deg", self.bedding_dip_deg, -90.0, 90.0)?;
        if let Some(spacing) = self.strata_spacing_m {
            bounded("strata_spacing_m", spacing, 0.001, 1000.0)?;
        }
        if let Some(roundness) = self.roundness {
            bounded("roundness", roundness, 0.0, 1.0)?;
        }
        if self
            .fracture_count
            .is_some_and(|count| !(2..=64).contains(&count))
        {
            return Err("fracture_count must be between 2 and 64".into());
        }
        let structure = &self.structure;
        bounded(
            "joint_azimuth_deg",
            structure.joint_azimuth_deg,
            -360.0,
            360.0,
        )?;
        bounded("joint_dip_deg", structure.joint_dip_deg, -90.0, 90.0)?;
        bounded("column_tilt_deg", structure.column_tilt_deg, -85.0, 85.0)?;
        bounded("fault_throw_m", structure.fault_throw_m, -500.0, 500.0)?;
        bounded("crown_fraction", structure.crown_fraction, 0.18, 0.86)?;
        if let Some(width) = structure.column_width_m {
            bounded("column_width_m", width, 0.005, 500.0)?;
        }
        if let Some(depth) = structure.face_detail_m {
            bounded("face_detail_m", depth, 0.0, 0.32)?;
        }
        if let Some(density) = structure.embedded_dressing {
            bounded("embedded_dressing", density, 0.0, 1.0)?;
        }
        if let Some(span) = structure.portal_ledge_m {
            bounded("portal_ledge_m", span, 0.0, 0.65)?;
        }
        if let Some(definition) = structure.rib_definition {
            bounded("rib_definition", definition, 0.0, 1.0)?;
        }
        if let Some(relief) = structure.surface_relief_m {
            bounded("surface_relief_m", relief, 0.0, 0.60)?;
        }
        if let Some(amplitude) = structure.fold_amplitude_m {
            bounded("fold_amplitude_m", amplitude, 0.0, 100.0)?;
        }
        if structure
            .facet_count
            .is_some_and(|count| !(3..=64).contains(&count))
        {
            return Err("facet_count must be between 3 and 64".into());
        }
        if self.weathering.len() > MAX_ROCK_WEATHERING_LAYERS {
            return Err(format!(
                "RockForge supports up to {MAX_ROCK_WEATHERING_LAYERS} weathering layers"
            ));
        }
        if self.attribute_splats.len() > MAX_ROCK_ATTRIBUTE_SPLATS {
            return Err(format!(
                "RockForge supports up to {MAX_ROCK_ATTRIBUTE_SPLATS} attribute splats"
            ));
        }
        for splat in &self.attribute_splats {
            splat.validate()?;
        }
        if self.passages.len() > MAX_ROCK_PASSAGES {
            return Err(format!(
                "RockForge supports up to {MAX_ROCK_PASSAGES} passages"
            ));
        }
        for passage in &self.passages {
            passage.validate()?;
        }
        for layer in &self.weathering {
            bounded("intensity", layer.intensity, 0.0, 1.0)?;
            bounded("feature_scale_m", layer.feature_scale_m, 0.001, 1000.0)?;
            bounded("azimuth_deg", layer.azimuth_deg, -360.0, 360.0)?;
            bounded("elevation_deg", layer.elevation_deg, -90.0, 90.0)?;
            if let Some([min, max]) = layer.height_range_m {
                bounded("height_range_m lower limit", min, -500.0, 500.0)?;
                bounded("height_range_m upper limit", max, min, 500.0)?;
            }
        }
        if self.material_id.is_empty()
            || self.material_id.len() > 128
            || self.material_id.chars().any(|c| c.is_control())
        {
            return Err("material_id must contain 1–128 bytes and no control characters".into());
        }
        self.finish.validate()
    }
}

fn bounded(label: &str, value: f32, min: f32, max: f32) -> Result<(), String> {
    if (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(format!("{label} must be between {min} and {max}"))
    }
}
