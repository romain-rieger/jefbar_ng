//! Instabilité élastique linéaire (critère statique de bifurcation) : (K + λ·K_G) φ = 0.
//!
//! * K_G est la rigidité géométrique construite sur les efforts intérieurs du calcul statique
//!   sous le chargement de référence : effort normal N (flambement par flexion) et moments
//!   fléchissants Mf2, Mf3 couplés à la torsion (déversement, flambement par flexion-torsion).
//! * λ est le coefficient multiplicateur critique de ce chargement (charge critique = λ × charge).
//! * Chaque poutre est subdivisée en sous-éléments (cubiques d'Hermite pour la flexion,
//!   linéaires pour la torsion). L'erreur décroît en 1/n⁴ pour le flambement par flexion et en
//!   1/n² dès que la torsion intervient (déversement) : avec 32 sous-éléments, < 0,001 % et
//!   < 0,2 % respectivement.
//! * Section bisymétrique, centre de torsion en G, gauchissement libre (sections pleines) ;
//!   charges appliquées au centre de gravité.

use crate::analysis::{self, SolveError};
use crate::element;
use crate::frame::V3;
use crate::linalg::Cholesky;
use crate::modal::{self, Discretisation, FreeSystem};
use crate::model::*;

pub use crate::modal::{EnergyShares, Mode, ModeKind};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BucklingOptions {
    /// Nombre de modes demandés.
    pub n_modes: usize,
    /// Sous-éléments par poutre (réduit automatiquement pour les grands modèles).
    pub subdivisions: usize,
}

impl Default for BucklingOptions {
    fn default() -> Self {
        BucklingOptions { n_modes: 6, subdivisions: 32 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum BucklingError {
    Static(SolveError),
    /// Aucune valeur propre positive : pas d'instabilité de bifurcation sous ce chargement.
    NoInstability,
}

impl std::fmt::Display for BucklingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BucklingError::Static(e) => write!(f, "{e}"),
            BucklingError::NoInstability => write!(
                f,
                "Aucune instabilité sous ce chargement : aucune poutre n'est comprimée ni assez fléchie \
                 pour flamber ou déverser."
            ),
        }
    }
}

impl std::error::Error for BucklingError {}

#[derive(Debug, Clone)]
pub struct BucklingResults {
    /// Modes triés par λ croissant ; `value` = λ.
    pub modes: Vec<Mode>,
    pub disc: Discretisation,
    /// Effort normal moyen dans chaque sous-poutre (traction > 0).
    pub axial: Vec<f64>,
}

impl BucklingResults {
    pub fn subdivisions(&self) -> usize {
        self.disc.subdivisions
    }

    /// Translations globales le long de la poutre d'origine `beam` pour le mode `mode`.
    pub fn mode_shape(&self, mode: usize, beam: usize, per_sub: usize) -> Vec<V3> {
        self.disc.shape_along(&self.modes[mode].shape, beam, per_sub)
    }

    /// Rotation de torsion le long de la poutre d'origine `beam` pour le mode `mode`.
    pub fn mode_twist(&self, mode: usize, beam: usize, per_sub: usize) -> Vec<f64> {
        self.disc.twist_along(&self.modes[mode].shape, beam, per_sub)
    }
}

/// Rigidité géométrique (sur les ddl libres du modèle subdivisé) pour le chargement de référence.
pub(crate) fn geometric(refined: &Model, sys: &FreeSystem, stat: &analysis::StaticResults) -> Vec<f64> {
    sys.assemble(refined, |bi| {
        let sec = &refined.sections[refined.beams[bi].section];
        let st = &stat.beams[bi];
        element::geometric_stiffness_full(st.length, (sec.j2 + sec.j3) / sec.area, |s| {
            let f = st.internal(s);
            (f.n, f.mf2, f.mf3)
        })
    })
}

/// Calcul des charges critiques et modes d'instabilité.
pub fn solve(m: &Model, sw: SelfWeight, opts: &BucklingOptions) -> Result<BucklingResults, BucklingError> {
    // contrôle préalable sur le modèle d'origine (messages avec la numérotation de l'utilisateur)
    analysis::solve(m, sw).map_err(BucklingError::Static)?;
    let disc = Discretisation::new(m, opts.subdivisions);
    let refined = &disc.refined;
    let stat = analysis::solve(refined, sw).map_err(BucklingError::Static)?;
    let axial: Vec<f64> = stat.beams.iter().map(|b| 0.5 * (b.internal(0.0).n + b.internal(b.length).n)).collect();

    let sys = FreeSystem::new(refined, sw).map_err(BucklingError::Static)?;
    let kff = sys.stiffness(refined);
    let gff: Vec<f64> = geometric(refined, &sys, &stat).into_iter().map(|v| -v).collect();
    let chol = Cholesky::factor(kff, sys.n).map_err(|e| BucklingError::Static(sys.mechanism(e)))?;
    let pairs = modal::eigen(&chol, &gff, sys.n);
    if pairs.is_empty() {
        return Err(BucklingError::NoInstability);
    }
    let modes = pairs
        .into_iter()
        .take(opts.n_modes.max(1))
        .map(|(mu, phi)| {
            let shape = sys.to_shape(&phi, refined.nodes.len());
            let energy = disc.energy(&shape);
            Mode { value: 1.0 / mu, shape, energy }
        })
        .collect();
    Ok(BucklingResults { modes, disc, axial })
}
