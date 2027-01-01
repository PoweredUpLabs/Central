//! The page width chosen with the layout width slider (`CVS.BLK.430.104.DSK`), kept per device.
//!
//! Stored as a sealed state file in the vault folder, so it is still there after a restart.
//! No file means nobody has moved the slider, and the type's Normal / Full width setting applies.

use serde::{Deserialize, Serialize};

use crate::store::side_file::{read_side_file, write_side_file};
use crate::vault::{VaultError, VaultManager};

const LAYOUT_WIDTH_FILE: &str = "layout_width.json";

/// Slider range, percent of the canvas.
pub const LAYOUT_WIDTH_MIN: f32 = 60.0;
pub const LAYOUT_WIDTH_MAX: f32 = 100.0;

#[derive(Debug, Serialize, Deserialize)]
struct LayoutWidthFile {
    percent: f32,
}

impl VaultManager {
    /// The width the person chose, or `None` if they never moved the slider.
    pub fn layout_width_percent(&self) -> Result<Option<f32>, VaultError> {
        let path = self.data_dir().join(LAYOUT_WIDTH_FILE);
        let key = self.side_key();
        let Some(raw) = read_side_file(key.as_ref(), "state-json", &path)? else {
            return Ok(None);
        };
        Ok(serde_json::from_slice::<LayoutWidthFile>(&raw)
            .ok()
            .filter(|file| file.percent.is_finite())
            .map(|file| file.percent.clamp(LAYOUT_WIDTH_MIN, LAYOUT_WIDTH_MAX)))
    }

    /// Remembers the width, clamped to 60% to 100%.
    pub fn set_layout_width_percent(&self, percent: f32) -> Result<(), VaultError> {
        if !percent.is_finite() {
            return Err(VaultError::InvalidInput(
                "layout width is not a number".into(),
            ));
        }
        let file = LayoutWidthFile {
            percent: percent.clamp(LAYOUT_WIDTH_MIN, LAYOUT_WIDTH_MAX),
        };
        write_side_file(
            self.side_key().as_ref(),
            "state-json",
            &self.data_dir().join(LAYOUT_WIDTH_FILE),
            &serde_json::to_vec_pretty(&file)?,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_survives_a_restart_and_stays_in_range() {
        let dir = tempfile::tempdir().unwrap();
        {
            let vault = VaultManager::init_or_load(dir.path()).unwrap();
            assert_eq!(vault.layout_width_percent().unwrap(), None);
            vault.set_layout_width_percent(72.0).unwrap();
            assert_eq!(vault.layout_width_percent().unwrap(), Some(72.0));
            vault.set_layout_width_percent(150.0).unwrap();
            assert_eq!(vault.layout_width_percent().unwrap(), Some(100.0));
            vault.set_layout_width_percent(10.0).unwrap();
            assert_eq!(vault.layout_width_percent().unwrap(), Some(60.0));
            assert!(vault.set_layout_width_percent(f32::NAN).is_err());
            vault.set_layout_width_percent(88.0).unwrap();
        }
        let again = VaultManager::init_or_load(dir.path()).unwrap();
        assert_eq!(again.layout_width_percent().unwrap(), Some(88.0));
    }
}
