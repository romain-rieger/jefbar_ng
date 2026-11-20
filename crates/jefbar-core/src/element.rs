//! Matrices élémentaires de la poutre droite de Navier-Bernoulli en 3D (repère local).
//!
//! Ordre des ddl locaux : (u1, u2, u3, θ1, θ2, θ3) à l'amont puis à l'aval.
//! Flexion dans le plan (x1,x2) : u2 et θ3 = u2', rigidité E·J2.
//! Flexion dans le plan (x1,x3) : u3 et θ2 = −u3', rigidité E·J3.

use nalgebra::{DMatrix, DVector, SMatrix, SVector};

pub type M12 = SMatrix<f64, 12, 12>;
pub type V12 = SVector<f64, 12>;

/// Rigidités d'une poutre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rigidities {
    pub l: f64,
    pub ea: f64,
    pub ej2: f64,
    pub ej3: f64,
    pub gi: f64,
}

/// Matrice de rigidité élémentaire 12×12.
pub fn stiffness(r: &Rigidities) -> M12 {
    let Rigidities { l, ea, ej2, ej3, gi } = *r;
    let mut k = M12::zeros();
    let mut set = |i: usize, j: usize, v: f64| {
        k[(i, j)] = v;
        k[(j, i)] = v;
    };
    // traction
    set(0, 0, ea / l);
    set(6, 6, ea / l);
    set(0, 6, -ea / l);
    // torsion
    set(3, 3, gi / l);
    set(9, 9, gi / l);
    set(3, 9, -gi / l);
    // flexion (x1,x2) : u2 (1,7), θ3 (5,11)
    let (a, b, c, d) = (12.0 * ej2 / l.powi(3), 6.0 * ej2 / l.powi(2), 4.0 * ej2 / l, 2.0 * ej2 / l);
    set(1, 1, a);
    set(7, 7, a);
    set(1, 7, -a);
    set(1, 5, b);
    set(1, 11, b);
    set(5, 7, -b);
    set(7, 11, -b);
    set(5, 5, c);
    set(11, 11, c);
    set(5, 11, d);
    // flexion (x1,x3) : u3 (2,8), θ2 (4,10)
    let (a, b, c, d) = (12.0 * ej3 / l.powi(3), 6.0 * ej3 / l.powi(2), 4.0 * ej3 / l, 2.0 * ej3 / l);
    set(2, 2, a);
    set(8, 8, a);
    set(2, 8, -a);
    set(2, 4, -b);
    set(2, 10, -b);
    set(4, 8, b);
    set(8, 10, b);
    set(4, 4, c);
    set(10, 10, c);
    set(4, 10, d);
    k
}

/// Vecteur des charges nodales équivalentes (forces exercées sur les nœuds par la charge)
/// pour une charge linéaire `qa` → `qb` (repère local, par unité de longueur).
/// Ces valeurs sont exactes (réactions d'encastrement changées de signe).
pub fn equivalent_loads(l: f64, qa: [f64; 3], qb: [f64; 3]) -> V12 {
    let mut f = V12::zeros();
    // axial
    f[0] = l * (2.0 * qa[0] + qb[0]) / 6.0;
    f[6] = l * (qa[0] + 2.0 * qb[0]) / 6.0;
    // transverse x2
    f[1] = l * (7.0 * qa[1] + 3.0 * qb[1]) / 20.0;
    f[7] = l * (3.0 * qa[1] + 7.0 * qb[1]) / 20.0;
    f[5] = l * l * (3.0 * qa[1] + 2.0 * qb[1]) / 60.0;
    f[11] = -l * l * (2.0 * qa[1] + 3.0 * qb[1]) / 60.0;
    // transverse x3
    f[2] = l * (7.0 * qa[2] + 3.0 * qb[2]) / 20.0;
    f[8] = l * (3.0 * qa[2] + 7.0 * qb[2]) / 20.0;
    f[4] = -l * l * (3.0 * qa[2] + 2.0 * qb[2]) / 60.0;
    f[10] = l * l * (2.0 * qa[2] + 3.0 * qb[2]) / 60.0;
    f
}

/// Condensation statique des ddl relâchés.
pub struct Condensed {
    /// Rigidité condensée (lignes/colonnes relâchées nulles).
    pub k: M12,
    /// Charges équivalentes condensées.
    pub f: V12,
    /// Matrice T telle que u_complet = T·u + t0 (u_c reconstruit).
    pub t: M12,
    pub t0: V12,
}

/// Condense les ddl `released` (indices 0..12). Renvoie `None` si les relâchements rendent
/// la poutre instable (bloc k_cc singulier).
pub fn condense(k: &M12, f: &V12, released: &[usize]) -> Option<Condensed> {
    if released.is_empty() {
        return Some(Condensed { k: *k, f: *f, t: M12::identity(), t0: V12::zeros() });
    }
    let nc = released.len();
    let retained: Vec<usize> = (0..12).filter(|i| !released.contains(i)).collect();
    let kcc = DMatrix::from_fn(nc, nc, |i, j| k[(released[i], released[j])]);
    if !is_positive_definite(&kcc) {
        return None;
    }
    let kcc_inv = kcc.clone().try_inverse()?;
    let mut t = M12::zeros();
    let mut t0 = V12::zeros();
    for &r in &retained {
        t[(r, r)] = 1.0;
    }
    let fc = DVector::from_fn(nc, |i, _| f[released[i]]);
    let t0c = &kcc_inv * fc; // u_c = kcc⁻¹ (f_c − k_cr u_r)
    for i in 0..nc {
        t0[released[i]] = t0c[i];
        for &r in &retained {
            let mut s = 0.0;
            for j in 0..nc {
                s -= kcc_inv[(i, j)] * k[(released[j], r)];
            }
            t[(released[i], r)] = s;
        }
    }
    let kc = t.transpose() * k * t;
    // f* = Tᵀ (f − k t0)
    let fcond = t.transpose() * (f - k * t0);
    Some(Condensed { k: kc, f: fcond, t, t0 })
}

/// Élimination de Gauss sans permutation avec contrôle relatif des pivots.
fn is_positive_definite(m: &DMatrix<f64>) -> bool {
    let n = m.nrows();
    let mut a = m.clone();
    for j in 0..n {
        let d0 = m[(j, j)];
        if !(d0 > 0.0) || a[(j, j)] <= 1e-10 * d0 {
            return false;
        }
        for i in j + 1..n {
            let f = a[(i, j)] / a[(j, j)];
            for k in j..n {
                a[(i, k)] -= f * a[(j, k)];
            }
        }
    }
    true
}

/// Fonctions de forme d'Hermite (ξ = s/L).
pub fn hermite(xi: f64, l: f64) -> [f64; 4] {
    let (x2, x3) = (xi * xi, xi * xi * xi);
    [1.0 - 3.0 * x2 + 2.0 * x3, l * (xi - 2.0 * x2 + x3), 3.0 * x2 - 2.0 * x3, l * (x3 - x2)]
}

/// Flèche particulière d'une poutre bi-encastrée sous charge linéaire qa → qb (EI v'''' = q).
pub fn fixed_fixed_deflection(s: f64, l: f64, ei: f64, qa: f64, qb: f64) -> f64 {
    let dq = qb - qa;
    let a = qa * l.powi(4) / 24.0 + dq * l.powi(4) / 120.0;
    let bp = qa * l.powi(3) / 6.0 + dq * l.powi(3) / 24.0;
    let c3 = (2.0 * a / l - bp) / (l * l);
    let c2 = (-a - c3 * l.powi(3)) / (l * l);
    (qa * s.powi(4) / 24.0 + dq * s.powi(5) / (120.0 * l) + c3 * s.powi(3) + c2 * s * s) / ei
}

/// Déplacement axial particulier d'une barre bi-encastrée sous charge axiale linéaire (EA u'' = −q).
pub fn fixed_fixed_axial(s: f64, l: f64, ea: f64, qa: f64, qb: f64) -> f64 {
    let dq = qb - qa;
    let c1 = qa * l / 2.0 + dq * l / 6.0;
    (-(qa * s * s / 2.0 + dq * s.powi(3) / (6.0 * l)) + c1 * s) / ea
}

// ------------------------------------------------------------------ intégration numérique

/// Points et poids de Gauss–Legendre à 4 points sur [0, 1] (exacts jusqu'au degré 7).
pub const GAUSS4: [(f64, f64); 4] = [
    (0.069_431_844_202_973_71, 0.173_927_422_568_726_9),
    (0.330_009_478_207_571_9, 0.326_072_577_431_273_1),
    (0.669_990_521_792_428_1, 0.326_072_577_431_273_1),
    (0.930_568_155_797_026_3, 0.173_927_422_568_726_9),
];

/// Fonctions de forme de la poutre (lignes de 12 coefficients sur les ddl locaux) en ξ = s/L.
pub struct ShapeRows {
    /// u1, u2, u3, θ1
    pub n: [V12; 4],
    /// dérivées premières par rapport à s : u1', u2', u3', θ1'
    pub d1: [V12; 4],
    /// dérivées secondes par rapport à s : u2'', u3''
    pub d2: [V12; 2],
}

pub fn shape_rows(xi: f64, l: f64) -> ShapeRows {
    let h = hermite(xi, l);
    let x2 = xi * xi;
    let hp = [-6.0 * xi + 6.0 * x2, l * (1.0 - 4.0 * xi + 3.0 * x2), 6.0 * xi - 6.0 * x2, l * (3.0 * x2 - 2.0 * xi)];
    let hpp = [-6.0 + 12.0 * xi, l * (-4.0 + 6.0 * xi), 6.0 - 12.0 * xi, l * (6.0 * xi - 2.0)];
    // u2 : ddl (1, 5, 7, 11) avec θ3 = u2' ; u3 : ddl (2, 4, 8, 10) avec θ2 = −u3'
    let row = |idx: [usize; 4], c: [f64; 4], sgn: [f64; 4], scale: f64| {
        let mut r = V12::zeros();
        for k in 0..4 {
            r[idx[k]] = sgn[k] * c[k] * scale;
        }
        r
    };
    let (i2, i3) = ([1, 5, 7, 11], [2, 4, 8, 10]);
    let (s2, s3) = ([1.0; 4], [1.0, -1.0, 1.0, -1.0]);
    let lin = |a: usize, b: usize, va: f64, vb: f64| {
        let mut r = V12::zeros();
        r[a] = va;
        r[b] = vb;
        r
    };
    ShapeRows {
        n: [lin(0, 6, 1.0 - xi, xi), row(i2, h, s2, 1.0), row(i3, h, s3, 1.0), lin(3, 9, 1.0 - xi, xi)],
        d1: [lin(0, 6, -1.0 / l, 1.0 / l), row(i2, hp, s2, 1.0 / l), row(i3, hp, s3, 1.0 / l), lin(3, 9, -1.0 / l, 1.0 / l)],
        d2: [row(i2, hpp, s2, 1.0 / (l * l)), row(i3, hpp, s3, 1.0 / (l * l))],
    }
}

/// Matrice de masse cohérente (inertie de rotation des sections négligée, sauf en torsion).
/// `rho` masse volumique, `area` aire S, `ip` moment polaire J2 + J3.
pub fn mass(l: f64, rho: f64, area: f64, ip: f64) -> M12 {
    let mut m = M12::zeros();
    for (xi, w) in GAUSS4 {
        let s = shape_rows(xi, l);
        let wl = w * l * rho;
        for k in 0..3 {
            m += wl * area * s.n[k] * s.n[k].transpose();
        }
        m += wl * ip * s.n[3] * s.n[3].transpose();
    }
    m
}

/// Matrice de rigidité géométrique complète : effort normal N (traction > 0, terme de Wagner
/// N·Ip/S pour la torsion) et couplage flexion-torsion par les moments Mf2, Mf3 (déversement).
///
/// Énergie du second ordre : ½∫ N (u2'² + u3'² + Ip/S θ1'²) ds + ∫ (Mf2 u2'' + Mf3 u3'') θ1 ds.
/// `forces(s)` renvoie (N, Mf2, Mf3) à l'abscisse s ; `ip_over_a` = (J2 + J3) / S.
pub fn geometric_stiffness_full(l: f64, ip_over_a: f64, forces: impl Fn(f64) -> (f64, f64, f64)) -> M12 {
    let mut k = M12::zeros();
    for (xi, w) in GAUSS4 {
        let s = shape_rows(xi, l);
        let (n, mf2, mf3) = forces(xi * l);
        let wl = w * l;
        k += wl * n * (s.d1[1] * s.d1[1].transpose() + s.d1[2] * s.d1[2].transpose() + ip_over_a * s.d1[3] * s.d1[3].transpose());
        let c2 = s.n[3] * s.d2[0].transpose();
        let c3 = s.n[3] * s.d2[1].transpose();
        k += wl * (mf2 * (c2 + c2.transpose()) + mf3 * (c3 + c3.transpose()));
    }
    k
}
