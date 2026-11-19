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

/// Matrice de rigidité géométrique (effort normal N, positif en traction).
/// `ip_over_a` = (J2 + J3) / S (terme de torsion).
pub fn geometric_stiffness(l: f64, n: f64, ip_over_a: f64) -> M12 {
    let mut k = M12::zeros();
    let c = n / l;
    let mut set = |i: usize, j: usize, v: f64| {
        k[(i, j)] = c * v;
        k[(j, i)] = c * v;
    };
    // plan (x1,x2)
    set(1, 1, 6.0 / 5.0);
    set(7, 7, 6.0 / 5.0);
    set(1, 7, -6.0 / 5.0);
    set(1, 5, l / 10.0);
    set(1, 11, l / 10.0);
    set(5, 7, -l / 10.0);
    set(7, 11, -l / 10.0);
    set(5, 5, 2.0 * l * l / 15.0);
    set(11, 11, 2.0 * l * l / 15.0);
    set(5, 11, -l * l / 30.0);
    // plan (x1,x3)
    set(2, 2, 6.0 / 5.0);
    set(8, 8, 6.0 / 5.0);
    set(2, 8, -6.0 / 5.0);
    set(2, 4, -l / 10.0);
    set(2, 10, -l / 10.0);
    set(4, 8, l / 10.0);
    set(8, 10, l / 10.0);
    set(4, 4, 2.0 * l * l / 15.0);
    set(10, 10, 2.0 * l * l / 15.0);
    set(4, 10, -l * l / 30.0);
    // torsion
    set(3, 3, ip_over_a);
    set(9, 9, ip_over_a);
    set(3, 9, -ip_over_a);
    k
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
