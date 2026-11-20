//! Modèle de données d'une structure (géométrie, matériaux, sections, liaisons, chargements).
//!
//! Conventions :
//! * Repère global OXYZ, OY = verticale ascendante (pour le poids propre).
//! * Repère local (x1, x2, x3) de chaque poutre : x1 orienté amont → aval,
//!   x2 et x3 axes principaux d'inertie de la section.
//! * Indices internes à partir de 0 ; l'interface affiche à partir de 1.

use serde::{Deserialize, Serialize};

/// Nom des 6 composantes de déplacement d'un nœud (repère global).
pub const DOF_NAMES: [&str; 6] = ["UX", "UY", "UZ", "WX", "WY", "WZ"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Units {
    pub force: String,
    pub length: String,
}

impl Units {
    /// Accélération de la pesanteur exprimée dans l'unité de longueur (par s²), pour passer
    /// du poids volumique ρg à la masse volumique ρ. `None` si l'unité n'est pas reconnue.
    pub fn gravity(&self) -> Option<f64> {
        const G: f64 = 9.80665;
        match self.length.trim() {
            "m" => Some(G),
            "dm" => Some(G * 10.0),
            "cm" => Some(G * 100.0),
            "mm" => Some(G * 1000.0),
            _ => None,
        }
    }
}

impl Default for Units {
    fn default() -> Self {
        Units { force: "N".into(), length: "mm".into() }
    }
}

/// Matériau élastique linéaire isotrope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Material {
    pub name: String,
    /// Module d'Young E.
    pub e: f64,
    /// Coefficient de Poisson ν.
    pub nu: f64,
    /// Poids volumique ρg (force / longueur³).
    pub gamma: f64,
}

impl Material {
    /// Module de Coulomb G = E / 2(1+ν).
    pub fn g(&self) -> f64 {
        self.e / (2.0 * (1.0 + self.nu))
    }
}

/// Type de section droite.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub name: String,
    /// Aire S.
    pub area: f64,
    /// J2 = ∫ x2² dS : inertie de flexion associée à Mf3 (flexion dans le plan (x1,x2)).
    pub j2: f64,
    /// J3 = ∫ x3² dS : inertie de flexion associée à Mf2 (flexion dans le plan (x1,x3)).
    pub j3: f64,
    /// Inertie (constante) de torsion I.
    pub it: f64,
    /// Indice du matériau.
    pub material: usize,
}

/// Nœud : coordonnées globales + conditions sur les 6 ddl.
/// `restraint[i] = Some(v)` : déplacement imposé (v = 0 pour une liaison), `None` : libre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    #[serde(default)]
    pub restraint: [Option<f64>; 6],
}

impl Node {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Node { x, y, z, restraint: [None; 6] }
    }
    pub fn pos(&self) -> [f64; 3] {
        [self.x, self.y, self.z]
    }
    pub fn with_support(mut self, kind: SupportKind) -> Self {
        self.restraint = kind.pattern();
        self
    }
    pub fn is_supported(&self) -> bool {
        self.restraint.iter().any(|r| r.is_some())
    }
}

/// Liaisons standard (mêmes libellés que JEFBAR 09).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SupportKind {
    Aucune,
    Encastrement,
    Rotule3D,
    ArticulationOX,
    ArticulationOY,
    ArticulationOZ,
    AppuiPlanOXY,
    AppuiPlanOYZ,
    AppuiPlanOXZ,
    NonStandard,
}

impl SupportKind {
    pub const ALL: [SupportKind; 10] = [
        SupportKind::Aucune,
        SupportKind::Encastrement,
        SupportKind::Rotule3D,
        SupportKind::ArticulationOX,
        SupportKind::ArticulationOY,
        SupportKind::ArticulationOZ,
        SupportKind::AppuiPlanOXY,
        SupportKind::AppuiPlanOYZ,
        SupportKind::AppuiPlanOXZ,
        SupportKind::NonStandard,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            SupportKind::Aucune => "Aucune liaison",
            SupportKind::Encastrement => "Encastrement",
            SupportKind::Rotule3D => "Rotule 3D",
            SupportKind::ArticulationOX => "Articulation // OX",
            SupportKind::ArticulationOY => "Articulation // OY",
            SupportKind::ArticulationOZ => "Articulation // OZ",
            SupportKind::AppuiPlanOXY => "Appui sur plan // OXY",
            SupportKind::AppuiPlanOYZ => "Appui sur plan // OYZ",
            SupportKind::AppuiPlanOXZ => "Appui sur plan // OXZ",
            SupportKind::NonStandard => "Liaison non standard",
        }
    }

    /// Ddl bloqués (valeur 0) pour une liaison standard.
    pub fn pattern(&self) -> [Option<f64>; 6] {
        let b = |m: [bool; 6]| {
            let mut r = [None; 6];
            for i in 0..6 {
                if m[i] {
                    r[i] = Some(0.0);
                }
            }
            r
        };
        match self {
            SupportKind::Aucune | SupportKind::NonStandard => [None; 6],
            SupportKind::Encastrement => b([true; 6]),
            SupportKind::Rotule3D => b([true, true, true, false, false, false]),
            SupportKind::ArticulationOX => b([true, true, true, false, true, true]),
            SupportKind::ArticulationOY => b([true, true, true, true, false, true]),
            SupportKind::ArticulationOZ => b([true, true, true, true, true, false]),
            SupportKind::AppuiPlanOXY => b([false, false, true, false, false, false]),
            SupportKind::AppuiPlanOYZ => b([true, false, false, false, false, false]),
            SupportKind::AppuiPlanOXZ => b([false, true, false, false, false, false]),
        }
    }

    /// Reconnaît une liaison standard à partir des ddl imposés (valeurs nulles).
    pub fn classify(r: &[Option<f64>; 6]) -> SupportKind {
        if r.iter().all(|v| v.is_none()) {
            return SupportKind::Aucune;
        }
        if r.iter().any(|v| matches!(v, Some(x) if *x != 0.0)) {
            return SupportKind::NonStandard;
        }
        for k in SupportKind::ALL {
            if k == SupportKind::Aucune || k == SupportKind::NonStandard {
                continue;
            }
            let p = k.pattern();
            if (0..6).all(|i| p[i].is_some() == r[i].is_some()) {
                return k;
            }
        }
        SupportKind::NonStandard
    }
}

/// Poutre droite à section constante reliant le nœud amont `a` au nœud aval `b`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Beam {
    pub a: usize,
    pub b: usize,
    pub section: usize,
    /// Rotation ψ (degrés) du repère local autour de x1.
    #[serde(default)]
    pub psi_deg: f64,
    /// Degrés de liberté internes (relâchements) en repère local :
    /// `releases[0]` extrémité amont, `releases[1]` extrémité aval,
    /// ordre (u1, u2, u3, θ1, θ2, θ3).
    #[serde(default)]
    pub releases: [[bool; 6]; 2],
}

impl Beam {
    pub fn new(a: usize, b: usize, section: usize) -> Self {
        Beam { a, b, section, psi_deg: 0.0, releases: [[false; 6]; 2] }
    }
    pub fn has_releases(&self) -> bool {
        self.releases.iter().flatten().any(|&r| r)
    }
}

/// Forces et couples appliqués à un nœud (repère global).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NodalLoad {
    pub node: usize,
    /// (FX, FY, FZ, CX, CY, CZ)
    pub values: [f64; 6],
}

/// Charge répartie à variation linéaire sur une poutre (repère local, par unité de longueur).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DistributedLoad {
    pub beam: usize,
    /// (p1, p2, p3) à l'extrémité amont.
    pub start: [f64; 3],
    /// (p1, p2, p3) à l'extrémité aval.
    pub end: [f64; 3],
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Loads {
    #[serde(default)]
    pub nodal: Vec<NodalLoad>,
    #[serde(default)]
    pub distributed: Vec<DistributedLoad>,
}

/// Prise en compte du poids propre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SelfWeight {
    #[default]
    Ignore,
    Include,
    Only,
}

impl SelfWeight {
    pub fn label(&self) -> &'static str {
        match self {
            SelfWeight::Ignore => "Poids propre ignoré",
            SelfWeight::Include => "Poids propre pris en compte",
            SelfWeight::Only => "Poids propre seul",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub name: String,
    pub units: Units,
    pub materials: Vec<Material>,
    pub sections: Vec<Section>,
    pub nodes: Vec<Node>,
    pub beams: Vec<Beam>,
    #[serde(default)]
    pub loads: Loads,
}

impl Default for Model {
    fn default() -> Self {
        Model {
            name: "nouvelle_structure".into(),
            units: Units::default(),
            materials: vec![],
            sections: vec![],
            nodes: vec![],
            beams: vec![],
            loads: Loads::default(),
        }
    }
}

impl Model {
    pub fn beam_length(&self, i: usize) -> f64 {
        let b = &self.beams[i];
        let (pa, pb) = (self.nodes[b.a].pos(), self.nodes[b.b].pos());
        ((pb[0] - pa[0]).powi(2) + (pb[1] - pa[1]).powi(2) + (pb[2] - pa[2]).powi(2)).sqrt()
    }

    /// Poids total de la structure.
    pub fn weight(&self) -> f64 {
        (0..self.beams.len())
            .map(|i| {
                let s = &self.sections[self.beams[i].section];
                self.materials[s.material].gamma * s.area * self.beam_length(i)
            })
            .sum()
    }

    /// Le problème est-il plan dans OXY (Z = 0, axes x2 dans le plan, pas de sollicitation hors plan) ?
    pub fn is_planar_xy(&self) -> bool {
        let tol = 1e-9 * self.scale().max(1.0);
        self.nodes.iter().all(|n| n.z.abs() <= tol)
            && self.beams.iter().all(|b| b.psi_deg.rem_euclid(180.0).abs() < 1e-9)
            && self.loads.nodal.iter().all(|l| l.values[2] == 0.0 && l.values[3] == 0.0 && l.values[4] == 0.0)
            && self.loads.distributed.iter().all(|d| d.start[2] == 0.0 && d.end[2] == 0.0)
    }

    /// Dimension caractéristique (diagonale de la boîte englobante).
    pub fn scale(&self) -> f64 {
        if self.nodes.is_empty() {
            return 1.0;
        }
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for n in &self.nodes {
            for (k, v) in n.pos().iter().enumerate() {
                lo[k] = lo[k].min(*v);
                hi[k] = hi[k].max(*v);
            }
        }
        let d = ((hi[0] - lo[0]).powi(2) + (hi[1] - lo[1]).powi(2) + (hi[2] - lo[2]).powi(2)).sqrt();
        if d > 0.0 { d } else { 1.0 }
    }

    /// Contrôle de cohérence ; renvoie la liste des problèmes détectés.
    pub fn validate(&self) -> Vec<String> {
        let mut e = Vec::new();
        if self.nodes.len() < 2 {
            e.push("Il faut au moins deux nœuds.".into());
        }
        if self.beams.is_empty() {
            e.push("Aucune poutre n'est définie.".into());
        }
        for (i, m) in self.materials.iter().enumerate() {
            if !(m.e > 0.0) {
                e.push(format!("Matériau {} : E doit être strictement positif.", i + 1));
            }
            if !(m.nu > -1.0 && m.nu < 0.5) {
                e.push(format!("Matériau {} : ν doit être dans ]-1 ; 0,5[.", i + 1));
            }
            if m.gamma < 0.0 {
                e.push(format!("Matériau {} : le poids volumique doit être positif.", i + 1));
            }
        }
        for (i, s) in self.sections.iter().enumerate() {
            if !(s.area > 0.0 && s.j2 > 0.0 && s.j3 > 0.0 && s.it > 0.0) {
                e.push(format!("Section {} : S, J2, J3 et I doivent être strictement positifs.", i + 1));
            }
            if s.material >= self.materials.len() {
                e.push(format!("Section {} : matériau inexistant.", i + 1));
            }
        }
        for (i, b) in self.beams.iter().enumerate() {
            if b.a >= self.nodes.len() || b.b >= self.nodes.len() {
                e.push(format!("Poutre {} : nœud inexistant.", i + 1));
                continue;
            }
            if b.a == b.b {
                e.push(format!("Poutre {} : nœuds amont et aval identiques.", i + 1));
            } else if self.beam_length(i) <= 0.0 {
                e.push(format!("Poutre {} : longueur nulle.", i + 1));
            }
            if b.section >= self.sections.len() {
                e.push(format!("Poutre {} : section inexistante.", i + 1));
            }
        }
        for l in &self.loads.nodal {
            if l.node >= self.nodes.len() {
                e.push(format!("Force appliquée au nœud {} inexistant.", l.node + 1));
            }
        }
        for l in &self.loads.distributed {
            if l.beam >= self.beams.len() {
                e.push(format!("Charge répartie sur la poutre {} inexistante.", l.beam + 1));
            }
        }
        let finite = |v: &[f64]| v.iter().all(|x| x.is_finite());
        for (i, m) in self.materials.iter().enumerate() {
            if !finite(&[m.e, m.nu, m.gamma]) {
                e.push(format!("Matériau {} : valeur non numérique ou infinie.", i + 1));
            }
        }
        for (i, s) in self.sections.iter().enumerate() {
            if !finite(&[s.area, s.j2, s.j3, s.it]) {
                e.push(format!("Section {} : valeur non numérique ou infinie.", i + 1));
            }
        }
        for (i, n) in self.nodes.iter().enumerate() {
            if !finite(&n.pos()) {
                e.push(format!("Nœud {} : coordonnée non numérique ou infinie.", i + 1));
            }
            if n.restraint.iter().flatten().any(|v| !v.is_finite()) {
                e.push(format!("Nœud {} : déplacement imposé non numérique ou infini.", i + 1));
            }
        }
        for (i, b) in self.beams.iter().enumerate() {
            if !b.psi_deg.is_finite() {
                e.push(format!("Poutre {} : angle ψ non numérique ou infini.", i + 1));
            }
        }
        for l in &self.loads.nodal {
            if !finite(&l.values) {
                e.push(format!("Action au nœud {} : valeur non numérique ou infinie.", l.node + 1));
            }
        }
        for l in &self.loads.distributed {
            if !finite(&l.start) || !finite(&l.end) {
                e.push(format!("Charge répartie sur la poutre {} : valeur non numérique ou infinie.", l.beam + 1));
            }
        }
        if !self.nodes.iter().any(|n| n.is_supported()) {
            e.push("La structure n'a aucune liaison avec le milieu extérieur.".into());
        }
        e
    }
}
