//! Outils communs aux problèmes aux valeurs propres (instabilité, vibrations) :
//! modèle subdivisé, assemblage sur les ddl libres, résolution K·φ = μ⁻¹·B·φ, modes.

use crate::analysis::{prepare, rotation12, Prepared, SolveError};
use crate::element::{self, M12, V12};
use crate::frame::{self, V3};
use crate::linalg::{Cholesky, SingularPivot};
use crate::model::*;
use nalgebra::{DMatrix, SymmetricEigen};

/// Part de l'énergie de déformation élastique φᵀKφ/2 d'un mode, par type de sollicitation.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EnergyShares {
    /// Traction-compression (ES).
    pub axial: f64,
    /// Flexion dans le plan (x1, x2), rigidité EJ2 (moment Mf3).
    pub flexion2: f64,
    /// Flexion dans le plan (x1, x3), rigidité EJ3 (moment Mf2).
    pub flexion3: f64,
    /// Torsion (GI).
    pub torsion: f64,
}

/// Nature d'un mode, d'après la répartition de son énergie de déformation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeKind {
    /// Flexion seule (flambement par flexion, mode de flexion).
    Flexion,
    /// Flexion et torsion couplées (déversement).
    FlexionTorsion,
    /// Torsion seule.
    Torsion,
    /// Traction-compression (mode longitudinal).
    Axial,
}

impl ModeKind {
    pub fn label(&self) -> &'static str {
        match self {
            ModeKind::Flexion => "flexion",
            ModeKind::FlexionTorsion => "flexion-torsion",
            ModeKind::Torsion => "torsion",
            ModeKind::Axial => "axial",
        }
    }
}

impl EnergyShares {
    pub fn kind(&self) -> ModeKind {
        let flex = self.flexion2 + self.flexion3;
        if self.axial >= 0.5 {
            ModeKind::Axial
        } else if self.torsion >= 0.95 {
            ModeKind::Torsion
        } else if self.torsion >= 0.05 && flex >= 0.05 {
            ModeKind::FlexionTorsion
        } else {
            ModeKind::Flexion
        }
    }
}

#[derive(Debug, Clone)]
pub struct Mode {
    /// Valeur propre « physique » : coefficient critique λ (instabilité) ou fréquence en Hz (vibrations).
    pub value: f64,
    /// Déplacements (6 ddl) des nœuds du modèle subdivisé, translation maximale normée à 1.
    pub shape: Vec<[f64; 6]>,
    pub energy: EnergyShares,
}

impl Mode {
    pub fn kind(&self) -> ModeKind {
        self.energy.kind()
    }
}

/// Modèle subdivisé utilisé pour représenter les déformées modales.
#[derive(Debug, Clone)]
pub struct Discretisation {
    pub refined: Model,
    /// Pour chaque poutre d'origine : indices des sous-poutres (ordre amont → aval).
    pub sub_beams: Vec<Vec<usize>>,
    pub subdivisions: usize,
}

/// Nombre de ddl libres visé au maximum (calcul dense).
const BUDGET: usize = 2400;

impl Discretisation {
    pub fn new(m: &Model, requested: usize) -> Self {
        let mut ns = requested.max(1);
        while ns > 2 && 6 * (m.nodes.len() + m.beams.len() * (ns - 1)) > BUDGET {
            ns -= 1;
        }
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
        Discretisation { refined: r, sub_beams: map, subdivisions: ns }
    }

    /// Déplacements locaux des extrémités de la sous-poutre `sb` pour la déformée `shape`,
    /// ddl internes (relâchés) reconstitués par condensation statique.
    pub fn end_dofs(&self, shape: &[[f64; 6]], sb: usize) -> [f64; 12] {
        let b = &self.refined.beams[sb];
        let (pa, pb) = (self.refined.nodes[b.a].pos(), self.refined.nodes[b.b].pos());
        let axes = frame::local_axes(pa, pb, b.psi_deg);
        let mut u = [0.0; 12];
        for (e, node) in [(0usize, b.a), (1, b.b)] {
            for o in [0usize, 3] {
                let v = frame::to_local(&axes, [shape[node][o], shape[node][o + 1], shape[node][o + 2]]);
                u[6 * e + o..6 * e + o + 3].copy_from_slice(&v);
            }
        }
        if !b.has_releases() {
            return u;
        }
        let rig = rigidities(&self.refined, sb);
        let released: Vec<usize> = (0..12).filter(|&j| b.releases[j / 6][j % 6]).collect();
        match element::condense(&element::stiffness(&rig), &V12::zeros(), &released) {
            Some(c) => {
                let full = c.t * V12::from_column_slice(&u);
                std::array::from_fn(|i| full[i])
            }
            None => u,
        }
    }

    /// Translations globales le long de la poutre d'origine `beam` (interpolation d'Hermite),
    /// `per_sub` intervalles par sous-élément, points amont → aval.
    pub fn shape_along(&self, shape: &[[f64; 6]], beam: usize, per_sub: usize) -> Vec<V3> {
        let mut pts = Vec::new();
        let per_sub = per_sub.max(1);
        for (k, &sb) in self.sub_beams[beam].iter().enumerate() {
            let b = &self.refined.beams[sb];
            let (pa, pb) = (self.refined.nodes[b.a].pos(), self.refined.nodes[b.b].pos());
            let l = frame::norm(frame::sub(pb, pa));
            let axes = frame::local_axes(pa, pb, b.psi_deg);
            let ue = self.end_dofs(shape, sb);
            let start = if k == 0 { 0 } else { 1 };
            for j in start..=per_sub {
                let xi = j as f64 / per_sub as f64;
                let h = element::hermite(xi, l);
                let u1 = ue[0] * (1.0 - xi) + ue[6] * xi;
                let u2 = h[0] * ue[1] + h[1] * ue[5] + h[2] * ue[7] + h[3] * ue[11];
                let u3 = h[0] * ue[2] - h[1] * ue[4] + h[2] * ue[8] - h[3] * ue[10];
                pts.push(frame::to_global(&axes, [u1, u2, u3]));
            }
        }
        pts
    }

    /// Rotation de torsion θ1 le long de la poutre d'origine `beam` (linéaire par sous-élément).
    pub fn twist_along(&self, shape: &[[f64; 6]], beam: usize, per_sub: usize) -> Vec<f64> {
        let mut out = Vec::new();
        let per_sub = per_sub.max(1);
        for (k, &sb) in self.sub_beams[beam].iter().enumerate() {
            let ue = self.end_dofs(shape, sb);
            let start = if k == 0 { 0 } else { 1 };
            for j in start..=per_sub {
                let xi = j as f64 / per_sub as f64;
                out.push(ue[3] * (1.0 - xi) + ue[9] * xi);
            }
        }
        out
    }

    /// Répartition de l'énergie de déformation élastique d'une déformée.
    pub fn energy(&self, shape: &[[f64; 6]]) -> EnergyShares {
        let mut e = EnergyShares::default();
        for sb in 0..self.refined.beams.len() {
            let q = V12::from_column_slice(&self.end_dofs(shape, sb));
            let k = element::stiffness(&rigidities(&self.refined, sb));
            let part = |idx: &[usize]| -> f64 {
                let mut s = 0.0;
                for &i in idx {
                    for &j in idx {
                        s += q[i] * k[(i, j)] * q[j];
                    }
                }
                s
            };
            e.axial += part(&[0, 6]);
            e.flexion2 += part(&[1, 5, 7, 11]);
            e.flexion3 += part(&[2, 4, 8, 10]);
            e.torsion += part(&[3, 9]);
        }
        let tot = e.axial + e.flexion2 + e.flexion3 + e.torsion;
        if tot > 0.0 {
            e.axial /= tot;
            e.flexion2 /= tot;
            e.flexion3 /= tot;
            e.torsion /= tot;
        }
        e
    }
}

pub(crate) fn rigidities(m: &Model, b: usize) -> element::Rigidities {
    let sec = &m.sections[m.beams[b].section];
    let mat = &m.materials[sec.material];
    element::Rigidities {
        l: m.beam_length(b),
        ea: mat.e * sec.area,
        ej2: mat.e * sec.j2,
        ej3: mat.e * sec.j3,
        gi: mat.g() * sec.it,
    }
}

/// Système réduit aux ddl libres du modèle subdivisé.
pub(crate) struct FreeSystem {
    pub prep: Vec<Prepared>,
    pub free: Vec<usize>,
    free_index: Vec<usize>,
    pub n: usize,
}

impl FreeSystem {
    pub fn new(refined: &Model, sw: SelfWeight) -> Result<Self, SolveError> {
        let prep = prepare(refined, sw)?;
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
        let n = free.len();
        Ok(FreeSystem { prep, free, free_index, n })
    }

    /// Assemble Σ Tᵀ·T_cᵀ·m_e·T_c·T sur les ddl libres, `local(bi)` donnant la matrice locale complète.
    pub fn assemble(&self, refined: &Model, local: impl Fn(usize) -> M12) -> Vec<f64> {
        let n = self.n;
        let mut out = vec![0.0; n * n];
        for (bi, p) in self.prep.iter().enumerate() {
            let t = rotation12(&p.axes);
            let me = t.transpose() * (p.cond.t.transpose() * local(bi) * p.cond.t) * t;
            let idx = crate::analysis::dof_index(refined, bi);
            for i in 0..12 {
                let fi = self.free_index[idx[i]];
                if fi == usize::MAX {
                    continue;
                }
                for j in 0..12 {
                    let fj = self.free_index[idx[j]];
                    if fj != usize::MAX {
                        out[fi * n + fj] += me[(i, j)];
                    }
                }
            }
        }
        out
    }

    /// Rigidité élastique (condensée) sur les ddl libres.
    pub fn stiffness(&self, refined: &Model) -> Vec<f64> {
        self.assemble(refined, |bi| self.prep[bi].k_local)
    }

    pub fn mechanism(&self, e: SingularPivot) -> SolveError {
        let g = self.free[e.index];
        SolveError::Mechanism { node: g / 6, dof: g % 6 }
    }

    pub fn to_shape(&self, phi: &[f64], n_nodes: usize) -> Vec<[f64; 6]> {
        let mut shape = vec![[0.0; 6]; n_nodes];
        for (fi, &g) in self.free.iter().enumerate() {
            shape[g / 6][g % 6] = phi[fi];
        }
        normalise(&mut shape);
        shape
    }
}

/// Norme une déformée : translation maximale égale à 1, de signe positif.
fn normalise(shape: &mut [[f64; 6]]) {
    let tmax = shape.iter().flat_map(|d| d[..3].iter()).fold(0.0f64, |a, &v| a.max(v.abs()));
    let rmax = shape.iter().flat_map(|d| d[3..].iter()).fold(0.0f64, |a, &v| a.max(v.abs()));
    let norm = if tmax > 1e-12 * rmax.max(1e-300) { tmax } else { rmax };
    if norm == 0.0 {
        return;
    }
    let mut big = 0.0f64;
    let range = if tmax > 1e-12 * rmax.max(1e-300) { 0..3 } else { 3..6 };
    for d in shape.iter() {
        for &v in &d[range.clone()] {
            if v.abs() > big.abs() {
                big = v;
            }
        }
    }
    let k = if big < 0.0 { -1.0 } else { 1.0 } / norm;
    for d in shape.iter_mut() {
        for v in d.iter_mut() {
            *v *= k;
        }
    }
}

/// Problème K·φ = (1/μ)·B·φ, K symétrique définie positive (factorisée), B symétrique.
/// Renvoie les couples (μ, φ) de μ > 0, par μ décroissant (donc 1/μ croissant).
pub(crate) fn eigen(chol: &Cholesky, b: &[f64], n: usize) -> Vec<(f64, Vec<f64>)> {
    // A = L⁻¹ B L⁻ᵀ, symétrique
    let mut lb = vec![0.0; n * n]; // L⁻¹ B, stockée par colonnes
    for j in 0..n {
        let col: Vec<f64> = (0..n).map(|i| b[i * n + j]).collect();
        let y = chol.forward(&col);
        lb[j * n..(j + 1) * n].copy_from_slice(&y);
    }
    let mut a = DMatrix::<f64>::zeros(n, n);
    for j in 0..n {
        let row: Vec<f64> = (0..n).map(|i| lb[i * n + j]).collect();
        let y = chol.forward(&row);
        for i in 0..n {
            a[(i, j)] = y[i];
        }
    }
    let a = (&a + a.transpose()) * 0.5;
    let eig = SymmetricEigen::new(a);
    let mut order: Vec<usize> = (0..n).filter(|&i| eig.eigenvalues[i] > 0.0).collect();
    order.sort_by(|&i, &j| eig.eigenvalues[j].partial_cmp(&eig.eigenvalues[i]).unwrap());
    // seuil rapporté à la plus grande valeur propre en valeur absolue : en traction pure, toutes
    // les valeurs propres sont ≤ 0 et les résidus d'arrondi positifs doivent être écartés
    let scale = eig.eigenvalues.iter().fold(0.0f64, |a, &v| a.max(v.abs()));
    order.retain(|&i| eig.eigenvalues[i] > 1e-9 * scale);
    order
        .into_iter()
        .map(|k| {
            let y: Vec<f64> = (0..n).map(|i| eig.eigenvectors[(i, k)]).collect();
            (eig.eigenvalues[k], chol.backward(&y))
        })
        .collect()
}
