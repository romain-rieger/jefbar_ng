//! Repère local d'une poutre.

pub type V3 = [f64; 3];

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}
pub fn unit(a: V3) -> V3 {
    let n = norm(a);
    scale(a, 1.0 / n)
}

/// Axes locaux (x1, x2, x3) exprimés dans le repère global (lignes de la matrice de passage).
///
/// Orientation par défaut (ψ = 0) : x3 = x1 × x2 avec x2 = Z × x1 normé, de sorte que pour
/// une structure dans le plan OXY, x2 est dans ce plan et x3 = Z (option par défaut de JEFBAR).
/// Si la poutre est parallèle à Z, x2 = Y. ψ fait ensuite tourner (x2, x3) autour de x1.
pub fn local_axes(pa: V3, pb: V3, psi_deg: f64) -> [V3; 3] {
    let x = unit(sub(pb, pa));
    let z_glob = [0.0, 0.0, 1.0];
    let y0 = if norm(cross(z_glob, x)) > 1e-9 { unit(cross(z_glob, x)) } else { [0.0, 1.0, 0.0] };
    let z0 = cross(x, y0);
    let (s, c) = psi_deg.to_radians().sin_cos();
    let y = add(scale(y0, c), scale(z0, s));
    let z = add(scale(y0, -s), scale(z0, c));
    [x, y, z]
}

/// Projection d'un vecteur global dans le repère local.
pub fn to_local(r: &[V3; 3], v: V3) -> V3 {
    [dot(r[0], v), dot(r[1], v), dot(r[2], v)]
}

/// Expression globale d'un vecteur local.
pub fn to_global(r: &[V3; 3], v: V3) -> V3 {
    add(add(scale(r[0], v[0]), scale(r[1], v[1])), scale(r[2], v[2]))
}
