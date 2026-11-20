//! Fichier projet JEFBAR NG (`.jfb`) : JSON lisible et versionné.

use crate::model::{Model, SelfWeight};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const FORMAT: &str = "jefbar-ng";
pub const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub format: String,
    pub version: u32,
    pub model: Model,
    #[serde(default)]
    pub self_weight: SelfWeight,
    /// Seuil d'écrêtage des valeurs quasi nulles à l'affichage.
    #[serde(default = "default_threshold")]
    pub threshold: f64,
    #[serde(default = "default_modes")]
    pub buckling_modes: usize,
    /// Sous-éléments par poutre pour les analyses modales (instabilité et vibrations).
    #[serde(default = "default_subdivisions")]
    pub buckling_subdivisions: usize,
    #[serde(default = "default_modes")]
    pub vibration_modes: usize,
    /// Fraction P/P_cr pour les vibrations sous charge.
    #[serde(default = "default_fraction")]
    pub load_fraction: f64,
    /// Analyses lancées par « Calculer » en plus du calcul statique.
    #[serde(default = "default_true")]
    pub run_instability: bool,
    #[serde(default)]
    pub run_dynamics: bool,
}

fn default_threshold() -> f64 {
    1e-9
}
fn default_modes() -> usize {
    6
}
fn default_true() -> bool {
    true
}
fn default_fraction() -> f64 {
    0.5
}
fn default_subdivisions() -> usize {
    32
}

impl Project {
    pub fn new(model: Model) -> Self {
        Project {
            format: FORMAT.into(),
            version: VERSION,
            model,
            self_weight: SelfWeight::Ignore,
            threshold: default_threshold(),
            buckling_modes: default_modes(),
            buckling_subdivisions: default_subdivisions(),
            vibration_modes: default_modes(),
            load_fraction: default_fraction(),
            run_instability: true,
            run_dynamics: false,
        }
    }

    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| e.to_string())
    }

    pub fn from_json(s: &str) -> Result<Self, String> {
        let p: Project = serde_json::from_str(s).map_err(|e| format!("fichier projet illisible : {e}"))?;
        if p.format != FORMAT {
            return Err(format!("ce n'est pas un fichier {FORMAT}"));
        }
        if p.version > VERSION {
            return Err(format!("fichier créé par une version plus récente (format {})", p.version));
        }
        Ok(p)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let s = self.to_json()?;
        std::fs::write(path, s).map_err(|e| format!("écriture de {} impossible : {e}", path.display()))
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let s = std::fs::read_to_string(path).map_err(|e| format!("lecture de {} impossible : {e}", path.display()))?;
        Self::from_json(&s)
    }
}
