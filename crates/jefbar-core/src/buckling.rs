//! Flambement linéaire (bifurcation d'Euler) : (K + λ·K_G(N)) φ = 0.
//!
//! * N est l'effort normal du calcul statique sous le chargement de référence ;
//!   λ est le coefficient multiplicateur critique de ce chargement (charge critique = λ × charge).
//! * Chaque poutre est subdivisée en sous-éléments (cubiques d'Hermite) pour représenter
//!   la déformée de flambement : l'erreur sur λ est < 0,02 % avec 8 sous-éléments.
//! * Seul le flambement par flexion est représenté (pas de déversement, pas de flexion-torsion
//!   des sections ouvertes à parois minces).

use crate::analysis::{self, prepare, rotation12, SolveError};
use crate::element::{self, M12};
use crate::frame::{self, V3};
use crate::linalg::Cholesky;
use crate::model::*;
use nalgebra::{DMatrix, SymmetricEigen};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BucklingOptions {
    /// Nombre de modes demandés.
    pub n_modes: usize,
    /// Sous-éléments par poutre (réduit automatiquement pour les grands modèles).
    pub subdivisions: usize,
}

impl Default for BucklingOptions {
    fn default() -> Self {
        BucklingOptions { n_modes: 6, subdivisions: 8 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum BucklingError {
    Static(SolveError),
    /// Aucun élément n'est comprimé : pas d'instabilité de bifurcation possible.
    NoCompression,
}

impl std::fmt::Display for BucklingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BucklingError::Static(e) => write!(f, "{e}"),
            BucklingError::NoCompression => write!(
                f,
                "Aucune instabilité : sous ce chargement, aucune poutre n'est comprimée \
                 (ou les modes trouvés correspondent à un chargement de signe opposé)."
            ),
        }
    }
}

impl std::error::Error for BucklingError {}

#[derive(Debug, Clone)]
pub struct Mode {
    /// Coefficient critique λ (charge critique = λ × chargement appliqué).
    pub factor: f64,
    /// Déplacements (6 ddl) des nœuds du modèle subdivisé, translation maximale normée à 1.
    pub shape: Vec<[f64; 6]>,
}

#[derive(Debug, Clone)]
pub struct BucklingResults {
    pub modes: Vec<Mode>,
    /// Modèle subdivisé utilisé pour le calcul.
    pub refined: Model,
    /// Pour chaque poutre d'origine : indices des sous-poutres du modèle subdivisé (ordre amont → aval).
    pub sub_beams: Vec<Vec<usize>>,
    pub subdivisions: usize,
    /// Effort normal moyen dans chaque sous-poutre (traction > 0).
    pub axial: Vec<f64>,
}

impl BucklingResults {
    /// Déplacements globaux (translations) le long de la poutre d'origine `beam` pour le mode `mode`,
    /// `per_sub` intervalles par sous-élément (interpolation d'Hermite). Points amont → aval.
    pub fn mode_shape(&self, mode: usize, beam: usize, per_sub: usize) -> Vec<V3> {
        let shape = &self.modes[mode].shape;
        let mut pts = Vec::new();
        let per_sub = per_sub.max(1);
        for (k, &sb) in self.sub_beams[beam].iter().enumerate() {
            let b = &self.refined.beams[sb];
            let (pa, pb) = (self.refined.nodes[b.a].pos(), self.refined.nodes[b.b].pos());
            let l = frame::norm(frame::sub(pb, pa));
            let axes = frame::local_axes(pa, pb, b.psi_deg);
            let ua: [f64; 6] = shape[b.a];
            let ub: [f64; 6] = shape[b.b];
            let loc = |v: &[f64; 6], o: usize| frame::to_local(&axes, [v[o], v[o + 1], v[o + 2]]);
            let (ta, ra, tb, rb) = (loc(&ua, 0), loc(&ua, 3), loc(&ub, 0), loc(&ub, 3));
            let start = if k == 0 { 0 } else { 1 };
            for j in start..=per_sub {
                let xi = j as f64 / per_sub as f64;
                let h = element::hermite(xi, l);
                let u1 = ta[0] * (1.0 - xi) + tb[0] * xi;
                let u2 = h[0] * ta[1] + h[1] * ra[2] + h[2] * tb[1] + h[3] * rb[2];
                let u3 = h[0] * ta[2] - h[1] * ra[1] + h[2] * tb[2] - h[3] * rb[1];
                pts.push(frame::to_global(&axes, [u1, u2, u3]));
            }
        }
        pts
    }
}

/// Construit le modèle subdivisé.
fn refine(m: &Model, ns: usize) -> (Model, Vec<Vec<usize>>) {
    let mut r = m.clone();
    r.beams.clear();
    r.loads.distributed.clear();
    let mut map = Vec::with_capacity(m.beams.len());
    for (i, b) in m.beams.iter().enumerate() {
        let (pa, pb) = (m.nodes[b.a].pos(), m.nodes[b.b].pos());
        let mut ids = vec![b.a];
        for k in 1..ns {
            let t = k as f64 / ns as f64;
            let p = frame::add(pa, frame::scale(frame::sub(pb, pa), t));
            r.nodes.push(Node::new(p[0], p[1], p[2]));
            ids.push(r.nodes.len() - 1);
        }
        ids.push(b.b);
        let mut subs = Vec::with_capacity(ns);
        for k in 0..ns {
            let mut sb = Beam::new(ids[k], ids[k + 1], b.section);
            sb.psi_deg = b.psi_deg;
            if k == 0 {
                sb.releases[0] = b.releases[0];
            }
            if k == ns - 1 {
                sb.releases[1] = b.releases[1];
            }
            r.beams.push(sb);
            let idx = r.beams.len() - 1;
            subs.push(idx);
            for d in m.loads.distributed.iter().filter(|d| d.beam == i) {
                let lerp = |t: f64| -> [f64; 3] { std::array::from_fn(|c| d.start[c] + (d.end[c] - d.start[c]) * t) };
                r.loads.distributed.push(DistributedLoad {
                    beam: idx,
                    start: lerp(k as f64 / ns as f64),
                    end: lerp((k + 1) as f64 / ns as f64),
                });
            }
        }
        map.push(subs);
    }
    (r, map)
}

/// Calcul des charges critiques et modes de flambement.
pub fn solve(m: &Model, sw: SelfWeight, opts: &BucklingOptions) -> Result<BucklingResults, BucklingError> {
    // contrôle préalable sur le modèle d'origine (messages d'erreur avec la numérotation de l'utilisateur)
    analysis::solve(m, sw).map_err(BucklingError::Static)?;

    let budget = 2400usize; // ddl libres visés au maximum (calcul dense)
    let mut ns = opts.subdivisions.max(1);
    while ns > 2 && 6 * (m.nodes.len() + m.beams.len() * (ns - 1)) > budget {
        ns -= 1;
    }
    let (refined, sub_beams) = refine(m, ns);
    let stat = analysis::solve(&refined, sw).map_err(BucklingError::Static)?;
    let axial: Vec<f64> =
        stat.beams.iter().map(|b| 0.5 * (b.internal(0.0).n + b.internal(b.length).n)).collect();
    let nmax = axial.iter().fold(0.0f64, |a, &n| a.max(n.abs()));
    if !axial.iter().any(|&n| n < -1e-9 * nmax.max(1e-300)) {
        return Err(BucklingError::NoCompression);
    }

    // assemblage de K (condensée) et K_G
    let prep = prepare(&refined, sw).map_err(BucklingError::Static)?;
    let ndof = 6 * refined.nodes.len();
    let mut free_index = vec![usize::MAX; ndof];
    let mut free = Vec::new();
    for (i, n) in refined.nodes.iter().enumerate() {
        for k in 0..6 {
            if n.restraint[k].is_none() {
                free_index[6 * i + k] = free.len();
                free.push(6 * i + k);
            }
        }
    }
    let nf = free.len();
    let mut kff = vec![0.0; nf * nf];
    let mut gff = vec![0.0; nf * nf];
    for (bi, p) in prep.iter().enumerate() {
        let t = rotation12(&p.axes);
        let sec = &refined.sections[refined.beams[bi].section];
        let kg_local: M12 = element::geometric_stiffness(p.rig.l, axial[bi], (sec.j2 + sec.j3) / sec.area);
        let kg_cond = p.cond.t.transpose() * kg_local * p.cond.t;
        let ke = t.transpose() * p.cond.k * t;
        let ge = t.transpose() * kg_cond * t;
        let idx = analysis::dof_index(&refined, bi);
        for i in 0..12 {
            let fi = free_index[idx[i]];
            if fi == usize::MAX {
                continue;
            }
            for j in 0..12 {
                let fj = free_index[idx[j]];
                if fj == usize::MAX {
                    continue;
                }
                kff[fi * nf + fj] += ke[(i, j)];
                gff[fi * nf + fj] += ge[(i, j)];
            }
        }
    }
    let chol = Cholesky::factor(kff, nf).map_err(|e| {
        let g = free[e.index];
        BucklingError::Static(SolveError::Mechanism { node: g / 6, dof: g % 6 })
    })?;

    // A = L⁻¹ (−K_G) L⁻ᵀ, symétrique
    let mut b = vec![0.0; nf * nf]; // B = L⁻¹(−K_G), stockée par colonnes
    for j in 0..nf {
        let col: Vec<f64> = (0..nf).map(|i| -gff[i * nf + j]).collect();
        let y = chol.forward(&col);
        b[j * nf..(j + 1) * nf].copy_from_slice(&y);
    }
    // A = L⁻¹ Bᵀ : colonne j de Bᵀ = ligne j de B
    let mut a = DMatrix::<f64>::zeros(nf, nf);
    for j in 0..nf {
        let row: Vec<f64> = (0..nf).map(|i| b[i * nf + j]).collect();
        let y = chol.forward(&row);
        for i in 0..nf {
            a[(i, j)] = y[i];
        }
    }
    let a = (&a + a.transpose()) * 0.5;
    let eig = SymmetricEigen::new(a);
    let mut order: Vec<usize> = (0..nf).filter(|&i| eig.eigenvalues[i] > 0.0).collect();
    order.sort_by(|&i, &j| eig.eigenvalues[j].partial_cmp(&eig.eigenvalues[i]).unwrap());
    let mu_max = order.first().map(|&i| eig.eigenvalues[i]).unwrap_or(0.0);
    order.retain(|&i| eig.eigenvalues[i] > 1e-10 * mu_max);
    if order.is_empty() {
        return Err(BucklingError::NoCompression);
    }
    let mut modes = Vec::new();
    for &k in order.iter().take(opts.n_modes.max(1)) {
        let y: Vec<f64> = (0..nf).map(|i| eig.eigenvectors[(i, k)]).collect();
        let phi = chol.backward(&y);
        let mut shape = vec![[0.0; 6]; refined.nodes.len()];
        for (fi, &g) in free.iter().enumerate() {
            shape[g / 6][g % 6] = phi[fi];
        }
        let tmax = shape.iter().flat_map(|d| d[..3].iter()).fold(0.0f64, |a, &v| a.max(v.abs()));
        let rmax = shape.iter().flat_map(|d| d[3..].iter()).fold(0.0f64, |a, &v| a.max(v.abs()));
        let norm = if tmax > 1e-12 * rmax.max(1e-300) { tmax } else { rmax };
        // signe : composante de plus grande amplitude positive
        let mut big = 0.0f64;
        for d in &shape {
            for &v in &d[..3] {
                if v.abs() > big.abs() {
                    big = v;
                }
            }
        }
        let sgn = if big < 0.0 { -1.0 } else { 1.0 };
        for d in shape.iter_mut() {
            for v in d.iter_mut() {
                *v *= sgn / norm;
            }
        }
        modes.push(Mode { factor: 1.0 / eig.eigenvalues[k], shape });
    }
    Ok(BucklingResults { modes, refined, sub_beams, subdivisions: ns, axial })
}
