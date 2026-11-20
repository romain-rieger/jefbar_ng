//! Calcul statique linéaire par la méthode des déplacements et post-traitements.

use crate::element::{self, Rigidities, V12};
use crate::frame::{self, V3};
use crate::linalg::Cholesky;
use crate::model::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq)]
pub enum SolveError {
    /// Données incohérentes.
    Invalid(Vec<String>),
    /// La structure (ou un nœud) est un mécanisme : le ddl `dof` du nœud `node` n'est pas retenu.
    Mechanism { node: usize, dof: usize },
    /// Les degrés de liberté internes rendent une poutre instable.
    ReleaseMechanism { beam: usize },
}

impl std::fmt::Display for SolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SolveError::Invalid(v) => write!(f, "Données invalides :\n- {}", v.join("\n- ")),
            SolveError::Mechanism { node, dof } => write!(
                f,
                "La structure est un mécanisme : le déplacement {} du nœud {} n'est pas retenu.\n\
                 Vérifiez les liaisons externes et les degrés de liberté internes autour de ce nœud.",
                DOF_NAMES[*dof],
                node + 1
            ),
            SolveError::ReleaseMechanism { beam } => write!(
                f,
                "Les degrés de liberté internes de la poutre {} la rendent instable \
                 (par exemple rotation de torsion libérée aux deux extrémités).",
                beam + 1
            ),
        }
    }
}

impl std::error::Error for SolveError {}

/// Efforts intérieurs en une section (convention : actions de l'aval sur l'amont, repère local).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct InternalForces {
    pub n: f64,
    pub t2: f64,
    pub t3: f64,
    pub mt: f64,
    pub mf2: f64,
    pub mf3: f64,
}

impl InternalForces {
    pub fn get(&self, k: usize) -> f64 {
        [self.n, self.t2, self.t3, self.mt, self.mf2, self.mf3][k]
    }
    pub const NAMES: [&'static str; 6] = ["N", "T2", "T3", "Mt", "Mf2", "Mf3"];
}

/// Extremum d'un moment fléchissant en travée.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extremum {
    /// 4 = Mf2, 5 = Mf3.
    pub component: usize,
    pub s: f64,
    pub value: f64,
}

/// État d'une poutre après calcul (tout est exprimé en repère local).
#[derive(Debug, Clone)]
pub struct BeamState {
    pub length: f64,
    pub axes: [V3; 3],
    pub origin: V3,
    pub rig: Rigidities,
    /// Déplacements des extrémités de la poutre (ddl relâchés reconstitués).
    pub u_local: [f64; 12],
    /// Actions des nœuds sur les extrémités de la poutre.
    pub end_forces: [f64; 12],
    /// Charge répartie totale (y compris poids propre) amont / aval.
    pub q_start: [f64; 3],
    pub q_end: [f64; 3],
}

impl BeamState {
    fn q_integrals(&self, s: f64) -> ([f64; 3], [f64; 3]) {
        let l = self.length;
        let mut q = [0.0; 3];
        let mut i1 = [0.0; 3];
        for k in 0..3 {
            let (qa, dq) = (self.q_start[k], self.q_end[k] - self.q_start[k]);
            q[k] = qa * s + dq * s * s / (2.0 * l);
            i1[k] = qa * s * s / 2.0 + dq * s.powi(3) / (6.0 * l);
        }
        (q, i1)
    }

    /// Efforts intérieurs à l'abscisse s (0 ≤ s ≤ L).
    pub fn internal(&self, s: f64) -> InternalForces {
        let fa = &self.end_forces;
        let (q, i1) = self.q_integrals(s);
        InternalForces {
            n: -fa[0] - q[0],
            t2: -fa[1] - q[1],
            t3: -fa[2] - q[2],
            mt: -fa[3],
            mf2: -fa[4] - s * fa[2] - i1[2],
            mf3: -fa[5] + s * fa[1] + i1[1],
        }
    }

    /// Déplacement (u1, u2, u3) et rotation de torsion θ1 à l'abscisse s, repère local.
    pub fn local_displacement(&self, s: f64) -> [f64; 4] {
        let l = self.length;
        let xi = (s / l).clamp(0.0, 1.0);
        let u = &self.u_local;
        let h = element::hermite(xi, l);
        let r = &self.rig;
        let u1 = u[0] * (1.0 - xi) + u[6] * xi + element::fixed_fixed_axial(s, l, r.ea, self.q_start[0], self.q_end[0]);
        let u2 = h[0] * u[1] + h[1] * u[5] + h[2] * u[7] + h[3] * u[11]
            + element::fixed_fixed_deflection(s, l, r.ej2, self.q_start[1], self.q_end[1]);
        let u3 = h[0] * u[2] - h[1] * u[4] + h[2] * u[8] - h[3] * u[10]
            + element::fixed_fixed_deflection(s, l, r.ej3, self.q_start[2], self.q_end[2]);
        let t1 = u[3] * (1.0 - xi) + u[9] * xi;
        [u1, u2, u3, t1]
    }

    /// Déplacement global (translation) à l'abscisse s.
    pub fn global_displacement(&self, s: f64) -> V3 {
        let d = self.local_displacement(s);
        frame::to_global(&self.axes, [d[0], d[1], d[2]])
    }

    /// Point de la fibre moyenne (non déformée) à l'abscisse s.
    pub fn point(&self, s: f64) -> V3 {
        frame::add(self.origin, frame::scale(self.axes[0], s))
    }

    /// Extrema de Mf2 et Mf3 strictement à l'intérieur de la travée (effort tranchant nul).
    pub fn span_extrema(&self) -> Vec<Extremum> {
        let l = self.length;
        let fa = &self.end_forces;
        let mut out = Vec::new();
        // dMf3/ds = Fa2 + Q2(s) ; dMf2/ds = -(Fa3 + Q3(s))
        for (comp, k) in [(4usize, 2usize), (5, 1)] {
            let (c0, c1, c2) = (fa[k], self.q_start[k], (self.q_end[k] - self.q_start[k]) / (2.0 * l));
            let roots = quadratic_roots(c2, c1, c0);
            for s in roots {
                if s > 1e-9 * l && s < l * (1.0 - 1e-9) {
                    let v = self.internal(s).get(comp);
                    out.push(Extremum { component: comp, s, value: v });
                }
            }
        }
        out
    }
}

/// Racines réelles de a·s² + b·s + c = 0, par la forme numériquement stable
/// q = −(b + sgn(b)·√Δ)/2, s1 = q/a, s2 = c/q : pas d'annulation catastrophique quand a ≪ b
/// (charge quasi uniforme), et le cas a = 0 redonne la racine du premier degré.
fn quadratic_roots(a: f64, b: f64, c: f64) -> Vec<f64> {
    let disc = b * b - 4.0 * a * c;
    if a == 0.0 || disc < 0.0 {
        return if a == 0.0 && b != 0.0 { vec![-c / b] } else { vec![] };
    }
    let q = -0.5 * (b + b.signum() * disc.sqrt());
    if q == 0.0 {
        return vec![0.0]; // b = c = 0 : racine double nulle
    }
    vec![q / a, c / q]
}

/// Résultats d'un calcul statique.
#[derive(Debug, Clone)]
pub struct StaticResults {
    pub self_weight: SelfWeight,
    /// (UX, UY, UZ, WX, WY, WZ) de chaque nœud, repère global.
    pub displacements: Vec<[f64; 6]>,
    /// Réactions (forces et couples) aux ddl imposés, nulles ailleurs.
    pub reactions: Vec<[f64; 6]>,
    pub beams: Vec<BeamState>,
}

impl StaticResults {
    /// Résultante et moment résultant en O de toutes les actions extérieures (chargement + réactions).
    /// Nuls à la précision numérique près si l'équilibre est satisfait.
    pub fn resultant_check(&self, m: &Model) -> (V3, V3) {
        let mut f = [0.0; 3];
        let mut mo = [0.0; 3];
        let mut add_force = |p: V3, force: V3, couple: V3| {
            f = frame::add(f, force);
            mo = frame::add(mo, frame::add(frame::cross(p, force), couple));
        };
        if self.self_weight != SelfWeight::Only {
            for l in &m.loads.nodal {
                let v = l.values;
                add_force(m.nodes[l.node].pos(), [v[0], v[1], v[2]], [v[3], v[4], v[5]]);
            }
        }
        for (i, n) in m.nodes.iter().enumerate() {
            let r = self.reactions[i];
            add_force(n.pos(), [r[0], r[1], r[2]], [r[3], r[4], r[5]]);
        }
        for b in &self.beams {
            let l = b.length;
            let qa = frame::to_global(&b.axes, b.q_start);
            let qb = frame::to_global(&b.axes, b.q_end);
            let total = frame::scale(frame::add(qa, qb), l / 2.0);
            let first = frame::add(frame::scale(qa, l * l / 6.0), frame::scale(qb, l * l / 3.0));
            let couple = frame::cross(b.axes[0], first);
            add_force(b.origin, total, couple);
        }
        (f, mo)
    }
}

impl StaticResults {
    /// Équilibre global satisfait : |ΣF| et |ΣM|/D (D = dimension de la structure) petits devant
    /// la somme des intensités de toutes les forces extérieures (nodales, réparties, réactions).
    pub fn is_balanced(&self, m: &Model) -> bool {
        let mut scale = 0.0;
        if self.self_weight != SelfWeight::Only {
            scale += m.loads.nodal.iter().map(|l| frame::norm([l.values[0], l.values[1], l.values[2]])).sum::<f64>();
        }
        scale += self.reactions.iter().map(|r| frame::norm([r[0], r[1], r[2]])).sum::<f64>();
        scale += self
            .beams
            .iter()
            .map(|b| 0.5 * b.length * (frame::norm(b.q_start) + frame::norm(b.q_end)))
            .sum::<f64>();
        if scale == 0.0 {
            return true; // aucune action : équilibre trivial
        }
        let (f, mo) = self.resultant_check(m);
        frame::norm(f) <= 1e-8 * scale && frame::norm(mo) <= 1e-8 * scale * m.scale()
    }
}

/// Données de chaque poutre prêtes pour l'assemblage.
pub(crate) struct Prepared {
    pub axes: [V3; 3],
    pub rig: Rigidities,
    pub k_local: element::M12,
    pub f_local: V12,
    pub cond: element::Condensed,
    pub q_start: [f64; 3],
    pub q_end: [f64; 3],
}

pub(crate) fn prepare(m: &Model, sw: SelfWeight) -> Result<Vec<Prepared>, SolveError> {
    let mut out = Vec::with_capacity(m.beams.len());
    for (i, b) in m.beams.iter().enumerate() {
        let (pa, pb) = (m.nodes[b.a].pos(), m.nodes[b.b].pos());
        let axes = frame::local_axes(pa, pb, b.psi_deg);
        let sec = &m.sections[b.section];
        let mat = &m.materials[sec.material];
        let l = m.beam_length(i);
        let rig = Rigidities { l, ea: mat.e * sec.area, ej2: mat.e * sec.j2, ej3: mat.e * sec.j3, gi: mat.g() * sec.it };
        let mut qa = [0.0; 3];
        let mut qb = [0.0; 3];
        if sw != SelfWeight::Only {
            for d in m.loads.distributed.iter().filter(|d| d.beam == i) {
                for k in 0..3 {
                    qa[k] += d.start[k];
                    qb[k] += d.end[k];
                }
            }
        }
        if sw != SelfWeight::Ignore {
            let w = frame::to_local(&axes, [0.0, -mat.gamma * sec.area, 0.0]);
            for k in 0..3 {
                qa[k] += w[k];
                qb[k] += w[k];
            }
        }
        let k_local = element::stiffness(&rig);
        let f_local = element::equivalent_loads(l, qa, qb);
        let released: Vec<usize> =
            (0..12).filter(|&j| b.releases[j / 6][j % 6]).collect();
        let cond = element::condense(&k_local, &f_local, &released).ok_or(SolveError::ReleaseMechanism { beam: i })?;
        out.push(Prepared { axes, rig, k_local, f_local, cond, q_start: qa, q_end: qb });
    }
    Ok(out)
}

/// Matrice 12×12 de passage local ← global (blocs diagonaux R).
pub(crate) fn rotation12(axes: &[V3; 3]) -> element::M12 {
    let mut t = element::M12::zeros();
    for blk in 0..4 {
        for i in 0..3 {
            for j in 0..3 {
                t[(3 * blk + i, 3 * blk + j)] = axes[i][j];
            }
        }
    }
    t
}

pub(crate) fn dof_index(m: &Model, b: usize) -> [usize; 12] {
    let (a, bb) = (m.beams[b].a, m.beams[b].b);
    std::array::from_fn(|j| if j < 6 { 6 * a + j } else { 6 * bb + j - 6 })
}

/// Calcul statique linéaire.
pub fn solve(m: &Model, sw: SelfWeight) -> Result<StaticResults, SolveError> {
    let errs = m.validate();
    if !errs.is_empty() {
        return Err(SolveError::Invalid(errs));
    }
    let prep = prepare(m, sw)?;
    let ndof = 6 * m.nodes.len();

    // assemblage global (dense)
    let mut kg = vec![0.0; ndof * ndof];
    let mut fg = vec![0.0; ndof];
    for (bi, p) in prep.iter().enumerate() {
        let t = rotation12(&p.axes);
        let ke = t.transpose() * p.cond.k * t;
        let fe = t.transpose() * p.cond.f;
        let idx = dof_index(m, bi);
        for i in 0..12 {
            fg[idx[i]] += fe[i];
            for j in 0..12 {
                kg[idx[i] * ndof + idx[j]] += ke[(i, j)];
            }
        }
    }
    if sw != SelfWeight::Only {
        for l in &m.loads.nodal {
            for k in 0..6 {
                fg[6 * l.node + k] += l.values[k];
            }
        }
    }

    // partition ddl libres / imposés
    let mut u = vec![0.0; ndof];
    let mut free = Vec::new();
    for (i, n) in m.nodes.iter().enumerate() {
        for k in 0..6 {
            match n.restraint[k] {
                Some(v) => u[6 * i + k] = v,
                None => free.push(6 * i + k),
            }
        }
    }
    let nf = free.len();
    let mut kff = vec![0.0; nf * nf];
    let mut rhs = vec![0.0; nf];
    for (a, &i) in free.iter().enumerate() {
        let row = &kg[i * ndof..(i + 1) * ndof];
        let mut s = fg[i];
        for (j, &uj) in u.iter().enumerate() {
            if uj != 0.0 {
                s -= row[j] * uj;
            }
        }
        rhs[a] = s;
        for (b, &j) in free.iter().enumerate() {
            kff[a * nf + b] = row[j];
        }
    }
    if nf > 0 {
        let chol = Cholesky::factor(kff, nf).map_err(|e| {
            let g = free[e.index];
            SolveError::Mechanism { node: g / 6, dof: g % 6 }
        })?;
        let x = chol.solve(&rhs);
        for (a, &i) in free.iter().enumerate() {
            u[i] = x[a];
        }
    }

    // réactions R = K u − F aux ddl imposés
    let mut reactions = vec![[0.0; 6]; m.nodes.len()];
    for (i, n) in m.nodes.iter().enumerate() {
        for k in 0..6 {
            if n.restraint[k].is_some() {
                let g = 6 * i + k;
                let row = &kg[g * ndof..(g + 1) * ndof];
                let ku: f64 = row.iter().zip(&u).map(|(a, b)| a * b).sum();
                reactions[i][k] = ku - fg[g];
            }
        }
    }

    // post-traitement des poutres
    let mut beams = Vec::with_capacity(prep.len());
    for (bi, p) in prep.iter().enumerate() {
        let t = rotation12(&p.axes);
        let idx = dof_index(m, bi);
        let ug = V12::from_fn(|i, _| u[idx[i]]);
        let ul_ret = t * ug;
        let ul = p.cond.t * ul_ret + p.cond.t0;
        let fend = p.k_local * ul - p.f_local;
        beams.push(BeamState {
            length: p.rig.l,
            axes: p.axes,
            origin: m.nodes[m.beams[bi].a].pos(),
            rig: p.rig,
            u_local: std::array::from_fn(|i| ul[i]),
            end_forces: std::array::from_fn(|i| fend[i]),
            q_start: p.q_start,
            q_end: p.q_end,
        });
    }

    let displacements = (0..m.nodes.len()).map(|i| std::array::from_fn(|k| u[6 * i + k])).collect();
    Ok(StaticResults { self_weight: sw, displacements, reactions, beams })
}
