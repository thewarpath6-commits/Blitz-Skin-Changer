//! Local skin-library manifest model and validation.
//! This crate stores metadata only; texture payloads remain user-owned local files.

use std::path::{Component, Path};

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SkinManifest {
    pub schema_version: u32,
    pub skin_id: String,
    pub tank_id: String,
    pub display_name: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    pub assets: Vec<TextureAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TextureAsset {
    pub asset_id: String,
    pub file: String,
    pub format: TextureFormat,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TextureFormat {
    Png,
    Jpeg,
    Webp,
    Dds,
    Pvr,
    Ktx,
    Unknown,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ManifestError {
    #[error("invalid JSON: {0}")]
    Json(String),
    #[error("unsupported manifest schema version: {0}")]
    SchemaVersion(u32),
    #[error("field must not be empty: {0}")]
    EmptyField(&'static str),
    #[error("skin must contain at least one texture asset")]
    NoAssets,
    #[error("duplicate asset id: {0}")]
    DuplicateAssetId(String),
    #[error("asset path must be a safe relative path: {0}")]
    UnsafeAssetPath(String),
    #[error("asset dimensions must both be present or both be absent: {0}")]
    IncompleteDimensions(String),
}

impl SkinManifest {
    pub fn from_json(json: &str) -> Result<Self, ManifestError> {
        let manifest: Self =
            serde_json::from_str(json).map_err(|error| ManifestError::Json(error.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn to_json_pretty(&self) -> Result<String, ManifestError> {
        self.validate()?;
        serde_json::to_string_pretty(self)
            .map_err(|error| ManifestError::Json(error.to_string()))
    }

    pub fn validate(&self) -> Result<(), ManifestError> {
        if self.schema_version != 1 {
            return Err(ManifestError::SchemaVersion(self.schema_version));
        }
        check_nonempty(&self.skin_id, "skin_id")?;
        check_nonempty(&self.tank_id, "tank_id")?;
        check_nonempty(&self.display_name, "display_name")?;
        if self.assets.is_empty() {
            return Err(ManifestError::NoAssets);
        }

        let mut ids = std::collections::HashSet::new();
        for asset in &self.assets {
            check_nonempty(&asset.asset_id, "asset_id")?;
            if !ids.insert(&asset.asset_id) {
                return Err(ManifestError::DuplicateAssetId(asset.asset_id.clone()));
            }
            if !is_safe_relative_path(&asset.file) {
                return Err(ManifestError::UnsafeAssetPath(asset.file.clone()));
            }
            if asset.width.is_some() != asset.height.is_some() {
                return Err(ManifestError::IncompleteDimensions(asset.asset_id.clone()));
            }
        }
        Ok(())
    }
}

fn check_nonempty(value: &str, field: &'static str) -> Result<(), ManifestError> {
    if value.trim().is_empty() {
        Err(ManifestError::EmptyField(field))
    } else {
        Ok(())
    }
}

fn is_safe_relative_path(value: &str) -> bool {
    if value.trim().is_empty() || value.contains('\\') {
        return false;
    }
    let path = Path::new(value);
    !path.is_absolute()
        && path.components().all(|component| {
            matches!(component, Component::Normal(_))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_manifest() -> SkinManifest {
        SkinManifest {
            schema_version: 1,
            skin_id: "is7-babayaga-custom".into(),
            tank_id: "ussr-is-7".into(),
            display_name: "Custom Baba Yaga".into(),
            author: Some("Local user".into()),
            description: None,
            assets: vec![TextureAsset {
                asset_id: "hull_albedo".into(),
                file: "textures/hull.png".into(),
                format: TextureFormat::Png,
                width: Some(2048),
                height: Some(2048),
            }],
        }
    }

    #[test]
    fn manifest_round_trip_json() {
        let original = valid_manifest();
        let json = original.to_json_pretty().unwrap();
        assert_eq!(SkinManifest::from_json(&json).unwrap(), original);
    }

    #[test]
    fn rejects_parent_directory_traversal() {
        let mut manifest = valid_manifest();
        manifest.assets[0].file = "../outside.png".into();
        assert!(matches!(
            manifest.validate(),
            Err(ManifestError::UnsafeAssetPath(_))
        ));
    }

    #[test]
    fn rejects_duplicate_asset_ids() {
        let mut manifest = valid_manifest();
        let mut duplicate = manifest.assets[0].clone();
        duplicate.file = "textures/turret.png".into();
        manifest.assets.push(duplicate);
        assert!(matches!(
            manifest.validate(),
            Err(ManifestError::DuplicateAssetId(_))
        ));
    }

    #[test]
    fn rejects_incomplete_dimensions() {
        let mut manifest = valid_manifest();
        manifest.assets[0].height = None;
        assert!(matches!(
            manifest.validate(),
            Err(ManifestError::IncompleteDimensions(_))
        ));
    }

    #[test]
    fn rejects_unknown_schema_version() {
        let mut manifest = valid_manifest();
        manifest.schema_version = 99;
        assert_eq!(
            manifest.validate(),
            Err(ManifestError::SchemaVersion(99))
        );
    }
}
