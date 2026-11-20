//! Vibrations libres de la structure, à vide ou sous charge (critère dynamique de stabilité).
//!
//! (K + Λ·K_G − ω²·M) φ = 0, avec M la matrice de masse cohérente (masse volumique ρ = ρg / g,
//! g déduit de l'unité de longueur), K_G la rigidité géométrique du chargement de référence et
//! Λ le multiplicateur de ce chargement (Λ = 0 : structure non chargée).
//!
//! Quand Λ croît vers le coefficient critique λ1 de l'instabilité, la plus basse fréquence tend
//! vers 0 : le critère dynamique (perte de raideur, ω → 0) rejoint le critère statique de
//! bifurcation. Pour le poteau bi-articulé, f1² = f0² (1 − P/P_cr) exactement.

use crate::analysis::{self, SolveError};
use crate::buckling;
use crate::element;
use crate::frame::V3;
use crate::linalg::Cholesky;
use crate::modal::{self, Discretisation, FreeSystem, Mode};
use crate::model::*;
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VibrationOptions {
    pub n_modes: usize,
    pub subdivisions: usize,
}

impl Default for VibrationOptions {
    fn default() -> Self {
        VibrationOptions { n_modes: 6, subdivisions: 32 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum VibrationError {
    Static(SolveError),
    /// Poids volumique nul : pas de masse.
    NoMass,
    /// Unité de longueur inconnue : g ne peut pas être déterminé.
    UnknownLengthUnit(String),
    /// Chargement au-delà de la charge critique : la structure n'est plus stable.
    BeyondCritical,
    /// Pas d'instabilité sous ce chargement : la courbe fréquence–charge n'a pas de sens.
    NoInstability,
}

impl std::fmt::Display for VibrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VibrationError::Static(e) => write!(f, "{e}"),
            VibrationError::NoMass => write!(
                f,
                "Pas de masse : définissez le poids volumique ρg des matériaux (panneau Modèle) pour calculer les vibrations."
            ),
            VibrationError::UnknownLengthUnit(u) => write!(
                f,
                "Unité de longueur « {u} » non reconnue : la masse ρ = ρg/g demande l'unité m, dm, cm ou mm."
            ),
            VibrationError::NoInstability => write!(
                f,
                "Aucune instabilité sous ce chargement (ni compression, ni flexion suffisante) : pas de charge critique à approcher."
            ),
            VibrationError::BeyondCritical => write!(
                f,
                "Chargement supérieur ou égal à la charge critique : la structure est instable, pas de vibration autour de cet équilibre."
            ),
        }
    }
}

impl std::error::Error for VibrationError {}

#[derive(Debug, Clone)]
pub struct VibrationResults {
    /// Modes triés par fréquence croissante ; `value` = fréquence f (Hz).
    pub modes: Vec<Mode>,
    pub disc: Discretisation,
    /// Multiplicateur Λ du chargement de référence (0 = à vide).
    pub load_factor: f64,
}

impl VibrationResults {
    pub fn subdivisions(&self) -> usize {
        self.disc.subdivisions
    }
    pub fn mode_shape(&self, mode: usize, beam: usize, per_sub: usize) -> Vec<V3> {
        self.disc.shape_along(&self.modes[mode].shape, beam, per_sub)
    }
    pub fn mode_twist(&self, mode: usize, beam: usize, per_sub: usize) -> Vec<f64> {
        self.disc.twist_along(&self.modes[mode].shape, beam, per_sub)
    }
}

/// Modes propres de vibration sous Λ fois le chargement de référence (Λ = 0 : à vide).
pub fn solve(m: &Model, sw: SelfWeight, opts: &VibrationOptions, load_factor: f64) -> Result<VibrationResults, VibrationError> {
    analysis::solve(m, sw).map_err(VibrationError::Static)?;
    let g = m.units.gravity().ok_or_else(|| VibrationError::UnknownLengthUnit(m.units.length.clone()))?;
    if m.materials.iter().all(|mt| mt.gamma <= 0.0) {
        return Err(VibrationError::NoMass);
    }
    let disc = Discretisation::new(m, opts.subdivisions);
    let refined = &disc.refined;
    let sys = FreeSystem::new(refined, sw).map_err(VibrationError::Static)?;
    let mut kff = sys.stiffness(refined);
    if load_factor != 0.0 {
        let stat = analysis::solve(refined, sw).map_err(VibrationError::Static)?;
        let gff = buckling::geometric(refined, &sys, &stat);
        for (k, g) in kff.iter_mut().zip(&gff) {
            *k += load_factor * g;
        }
    }
    let mff = sys.assemble(refined, |bi| {
        let sec = &refined.sections[refined.beams[bi].section];
        let mat = &refined.materials[sec.material];
        element::mass(refined.beam_length(bi), mat.gamma / g, sec.area, sec.j2 + sec.j3)
    });
    let chol = Cholesky::factor(kff, sys.n).map_err(|e| {
        if load_factor != 0.0 { VibrationError::BeyondCritical } else { VibrationError::Static(sys.mechanism(e)) }
    })?;
    // K φ = ω² M φ  ⇔  A y = μ y, μ = 1/ω²
    let pairs = modal::eigen(&chol, &mff, sys.n);
    if pairs.is_empty() {
        return Err(VibrationError::NoMass);
    }
    let modes = pairs
        .into_iter()
        .take(opts.n_modes.max(1))
        .map(|(mu, phi)| {
            let shape = sys.to_shape(&phi, refined.nodes.len());
            let energy = disc.energy(&shape);
            Mode { value: (1.0 / mu).sqrt() / (2.0 * PI), shape, energy }
        })
        .collect();
    Ok(VibrationResults { modes, disc, load_factor })
}

/// Point de la courbe fréquence–charge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoadFrequency {
    /// P / P_cr = Λ / λ1.
    pub fraction: f64,
    /// Plus basse fréquence propre (Hz) sous Λ = fraction × λ1.
    pub frequency: f64,
}

/// Plus basse fréquence propre en fonction de la fraction P/P_cr du chargement critique `lambda_cr`.
pub fn load_frequency_curve(
    m: &Model,
    sw: SelfWeight,
    opts: &VibrationOptions,
    lambda_cr: f64,
    fractions: &[f64],
) -> Result<Vec<LoadFrequency>, VibrationError> {
    let opts = VibrationOptions { n_modes: 1, ..*opts };
    fractions
        .iter()
        .map(|&fr| {
            let r = solve(m, sw, &opts, fr * lambda_cr)?;
            Ok(LoadFrequency { fraction: fr, frequency: r.modes[0].value })
        })
        .collect()
}

/// Fractions P/P_cr de la courbe fréquence–charge.
pub const CURVE_FRACTIONS: [f64; 13] = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.95, 0.98, 0.995];

/// Lien statique–dynamique : charge critique, courbe f1(P) et modes sous P = `fraction` × P_cr.
#[derive(Debug, Clone)]
pub struct Coupling {
    /// Coefficient critique λ1 du chargement de référence.
    pub lambda_cr: f64,
    pub buckling_kind: crate::modal::ModeKind,
    pub curve: Vec<LoadFrequency>,
    /// Modes de vibration sous Λ = fraction × λ1.
    pub loaded: VibrationResults,
    pub fraction: f64,
}

pub fn coupling(m: &Model, sw: SelfWeight, opts: &VibrationOptions, fraction: f64) -> Result<Coupling, VibrationError> {
    let bopts = buckling::BucklingOptions { n_modes: 1, subdivisions: opts.subdivisions };
    let bk = buckling::solve(m, sw, &bopts).map_err(|e| match e {
        buckling::BucklingError::Static(s) => VibrationError::Static(s),
        buckling::BucklingError::NoInstability => VibrationError::NoInstability,
    })?;
    let lambda_cr = bk.modes[0].value;
    let curve = load_frequency_curve(m, sw, opts, lambda_cr, &CURVE_FRACTIONS)?;
    let fraction = fraction.clamp(0.0, 0.995);
    let loaded = solve(m, sw, opts, fraction * lambda_cr)?;
    Ok(Coupling { lambda_cr, buckling_kind: bk.modes[0].kind(), curve, loaded, fraction })
}

/// Analyse dynamique complète : vibrations à vide et, s'il existe une charge critique,
/// courbe f(P) et modes sous P = `fraction` × P_cr.
#[derive(Debug, Clone)]
pub struct Dynamics {
    pub free: VibrationResults,
    pub coupling: Option<Coupling>,
    /// Raison de l'absence de couplage (pas d'instabilité sous ce chargement…).
    pub note: Option<String>,
}

pub fn analyse(m: &Model, sw: SelfWeight, opts: &VibrationOptions, fraction: f64) -> Result<Dynamics, VibrationError> {
    let free = solve(m, sw, opts, 0.0)?;
    let (coupling, note) = match coupling(m, sw, opts, fraction) {
        Ok(c) => (Some(c), None),
        Err(e @ VibrationError::NoInstability) => (None, Some(e.to_string())),
        Err(e) => return Err(e),
    };
    Ok(Dynamics { free, coupling, note })
}
