//! Lecture des fichiers binaires de JEFBAR 09 (Delphi 2006).
//!
//! Format reconstitué par rétro-ingénierie (enregistrements Pascal de taille fixe,
//! entiers 32 bits et réels `Double` little-endian, chaînes `string[n]` = octet de
//! longueur + n caractères Latin-1).
//!
//! `.STR` (7360 octets)
//! | offset | contenu |
//! |---|---|
//! | 0x0000 | unité de force `string[10]` |
//! | 0x000B | unité de longueur `string[10]` |
//! | 0x0018 | 2 × i32 (compteurs matériaux / sections), nb nœuds i32, nb poutres i32 |
//! | 0x0028 | 50 nœuds × 32 o : n° i32, 4 o, X, Y, Z (f64) |
//! | 0x0668 | 10 matériaux × 40 o : nom `string[15]`, E, ν, poids volumique |
//! | 0x07F8 | 30 sections × 64 o : nom `string[15]`, S, Iy, Iz, Kt, matériau `string[15]` |
//! | 0x0F78 | 100 poutres × 32 o : amont i32, aval i32, ψ (°) f64, section `string[15]` |
//! | 0x1BF8 | 50 codes de liaison i32 (1 encastrement … 10 aucune) |
//!
//! `.FOR` (14400 octets)
//! | offset | contenu |
//! |---|---|
//! | 0x0000 | 50 × 6 f64 : forces et couples nodaux (global) |
//! | 0x0960 | 100 × 6 f64 : charges réparties p1,p2,p3 amont puis aval (local) |
//! | 0x1C20 | 50 × 6 f64 : déplacements imposés (1E31 = libre) |
//! | 0x2580 | 100 × 12 i32 : degrés de liberté internes (amont puis aval) — *non vérifié sur un fichier réel* |
//!
//! `.RES` : 50 × 6 déplacements, 50 × 6 réactions, 100 × 2 × 6 actions des nœuds sur les
//! extrémités des poutres (repère local).
//!
//! Correspondance des inerties : `Iz` de JEFBAR (flexion dans le plan (x,y), moment Mz)
//! devient `J2 = ∫x2² dS`, `Iy` devient `J3 = ∫x3² dS`, `Kt` devient `I`.

use crate::model::*;
use std::path::{Path, PathBuf};

const MAX_NODES: usize = 50;
const MAX_MATS: usize = 10;
const MAX_SECS: usize = 30;
const MAX_BEAMS: usize = 100;
const STR_SIZE: usize = 0x1CC0;
const FOR_SIZE: usize = 0x3840;
const FREE: f64 = 1.0e30; // seuil : JEFBAR code « Libre » par 1E31

#[derive(Debug, thiserror::Error)]
pub enum LegacyError {
    #[error("lecture de {0} impossible : {1}")]
    Io(PathBuf, std::io::Error),
    #[error("{0} : taille {1} octets inattendue (attendu {2})")]
    Size(PathBuf, usize, usize),
    #[error("{0}")]
    Format(String),
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn i32(&self, off: usize) -> i32 {
        i32::from_le_bytes(self.0[off..off + 4].try_into().unwrap())
    }
    fn f64(&self, off: usize) -> f64 {
        f64::from_le_bytes(self.0[off..off + 8].try_into().unwrap())
    }
    /// `string[n]` Pascal : octet de longueur puis caractères Latin-1.
    fn pstr(&self, off: usize, max: usize) -> String {
        let len = (self.0[off] as usize).min(max);
        self.0[off + 1..off + 1 + len].iter().map(|&c| c as char).collect::<String>().trim().to_string()
    }
}

fn read(path: &Path, size: usize) -> Result<Vec<u8>, LegacyError> {
    let b = std::fs::read(path).map_err(|e| LegacyError::Io(path.to_path_buf(), e))?;
    if b.len() < size {
        return Err(LegacyError::Size(path.to_path_buf(), b.len(), size));
    }
    Ok(b)
}

fn code_to_support(code: i32) -> SupportKind {
    match code {
        1 => SupportKind::Encastrement,
        2 => SupportKind::Rotule3D,
        3 => SupportKind::ArticulationOX,
        4 => SupportKind::ArticulationOY,
        5 => SupportKind::ArticulationOZ,
        6 => SupportKind::AppuiPlanOXY,
        7 => SupportKind::AppuiPlanOYZ,
        8 => SupportKind::AppuiPlanOXZ,
        9 => SupportKind::NonStandard,
        _ => SupportKind::Aucune,
    }
}

/// Importe une structure JEFBAR 09 à partir du fichier `.STR` (le `.FOR` voisin est lu s'il existe).
pub fn import(str_path: &Path) -> Result<Model, LegacyError> {
    let b = read(str_path, STR_SIZE)?;
    let name = str_path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let f = match sibling(str_path, "for") {
        Some(p) => Some(read(&p, FOR_SIZE)?),
        None => None,
    };
    import_bytes(&name, &b, f.as_deref())
}

/// Fichier voisin de même nom et d'extension `ext`, quelle que soit la casse de l'extension
/// (`x.str` + `x.FOR`, fichiers copiés depuis Windows sur un disque sensible à la casse).
fn sibling(path: &Path, ext: &str) -> Option<PathBuf> {
    for e in [ext.to_uppercase(), ext.to_lowercase()] {
        let p = path.with_extension(&e);
        if p.is_file() {
            return Some(p);
        }
    }
    let stem = path.file_stem()?;
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    std::fs::read_dir(dir).ok()?.flatten().map(|d| d.path()).find(|p| {
        p.file_stem() == Some(stem) && p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case(ext))
    })
}

/// Importe une structure à partir du contenu des fichiers `.STR` et (facultatif) `.FOR`.
pub fn import_bytes(name: &str, str_bytes: &[u8], for_bytes: Option<&[u8]>) -> Result<Model, LegacyError> {
    if str_bytes.len() < STR_SIZE {
        return Err(LegacyError::Size(PathBuf::from(format!("{name}.STR")), str_bytes.len(), STR_SIZE));
    }
    let r = Reader(str_bytes);
    let name = name.to_string();
    let units = Units { force: r.pstr(0x00, 10), length: r.pstr(0x0B, 10) };
    let nn = r.i32(0x20);
    let nb = r.i32(0x24);
    if !(0..=MAX_NODES as i32).contains(&nn) || !(0..=MAX_BEAMS as i32).contains(&nb) {
        return Err(LegacyError::Format(format!(
            "{name} : nombre de nœuds ({nn}) ou de poutres ({nb}) invalide — ce n'est pas un fichier .STR de JEFBAR 09"
        )));
    }
    let (nn, nb) = (nn as usize, nb as usize);

    // matériaux
    let mut materials = Vec::new();
    for i in 0..MAX_MATS {
        let o = 0x668 + 40 * i;
        let n = r.pstr(o, 15);
        if n.is_empty() {
            continue;
        }
        materials.push(Material { name: n, e: r.f64(o + 16), nu: r.f64(o + 24), gamma: r.f64(o + 32) });
    }
    // sections
    let mut sections = Vec::new();
    for i in 0..MAX_SECS {
        let o = 0x7F8 + 64 * i;
        let n = r.pstr(o, 15);
        if n.is_empty() {
            continue;
        }
        let mat_name = r.pstr(o + 48, 15);
        let material = materials.iter().position(|m| m.name == mat_name).unwrap_or(0);
        sections.push(Section {
            name: n,
            area: r.f64(o + 16),
            j3: r.f64(o + 24), // Iy JEFBAR
            j2: r.f64(o + 32), // Iz JEFBAR
            it: r.f64(o + 40),
            material,
        });
    }
    // nœuds
    let mut nodes = Vec::with_capacity(nn);
    for i in 0..nn {
        let o = 0x28 + 32 * i;
        let mut n = Node::new(r.f64(o + 8), r.f64(o + 16), r.f64(o + 24));
        n.restraint = code_to_support(r.i32(0x1BF8 + 4 * i)).pattern();
        nodes.push(n);
    }
    // poutres
    let mut beams = Vec::with_capacity(nb);
    for i in 0..nb {
        let o = 0xF78 + 32 * i;
        let (a, bb) = (r.i32(o), r.i32(o + 4));
        if a < 1 || bb < 1 || a as usize > nn || bb as usize > nn {
            return Err(LegacyError::Format(format!("poutre {} : nœuds invalides ({a}, {bb})", i + 1)));
        }
        let sec_name = r.pstr(o + 16, 15);
        let section = sections.iter().position(|s| s.name == sec_name).unwrap_or(0);
        let mut beam = Beam::new(a as usize - 1, bb as usize - 1, section);
        beam.psi_deg = r.f64(o + 8);
        beams.push(beam);
    }

    let mut model = Model { name, units, materials, sections, nodes, beams, loads: Loads::default() };

    if let Some(f) = for_bytes {
        if f.len() < FOR_SIZE {
            return Err(LegacyError::Size(PathBuf::from(format!("{}.FOR", model.name)), f.len(), FOR_SIZE));
        }
        read_forces(f, &mut model);
    }
    Ok(model)
}

fn read_forces(b: &[u8], m: &mut Model) {
    let r = Reader(b);
    for i in 0..m.nodes.len() {
        let mut v = [0.0; 6];
        for (k, x) in v.iter_mut().enumerate() {
            *x = r.f64(48 * i + 8 * k);
        }
        if v.iter().any(|&x| x != 0.0) {
            m.loads.nodal.push(NodalLoad { node: i, values: v });
        }
        // déplacements imposés (ils incluent les ddl bloqués par les liaisons)
        let mut imp = [None; 6];
        for (k, x) in imp.iter_mut().enumerate() {
            let val = r.f64(0x1C20 + 48 * i + 8 * k);
            if val.abs() < FREE {
                *x = Some(val);
            }
        }
        if imp.iter().any(|x| x.is_some()) {
            m.nodes[i].restraint = imp;
        }
    }
    for i in 0..m.beams.len() {
        let o = 0x960 + 48 * i;
        let v: Vec<f64> = (0..6).map(|k| r.f64(o + 8 * k)).collect();
        if v.iter().any(|&x| x != 0.0) {
            m.loads.distributed.push(DistributedLoad { beam: i, start: [v[0], v[1], v[2]], end: [v[3], v[4], v[5]] });
        }
        let o = 0x2580 + 48 * i;
        for end in 0..2 {
            for k in 0..6 {
                m.beams[i].releases[end][k] = r.i32(o + 24 * end + 4 * k) != 0;
            }
        }
    }
}

/// Résultats stockés dans un fichier `.RES` (ancienne convention de signe JEFBAR).
#[derive(Debug, Clone)]
pub struct LegacyResults {
    pub displacements: Vec<[f64; 6]>,
    pub reactions: Vec<[f64; 6]>,
    /// `end_forces[poutre][extrémité]` : actions (3 forces, 3 moments) exercées par le nœud
    /// sur l'extrémité de la poutre, en repère local.
    pub end_forces: Vec<[[f64; 6]; 2]>,
}

pub fn read_results(path: &Path, n_nodes: usize, n_beams: usize) -> Result<LegacyResults, LegacyError> {
    let b = read(path, 0x3840)?;
    let r = Reader(&b);
    let six = |o: usize| -> [f64; 6] { std::array::from_fn(|k| r.f64(o + 8 * k)) };
    Ok(LegacyResults {
        displacements: (0..n_nodes).map(|i| six(48 * i)).collect(),
        reactions: (0..n_nodes).map(|i| six(0x960 + 48 * i)).collect(),
        end_forces: (0..n_beams).map(|i| [six(0x12C0 + 96 * i), six(0x12C0 + 96 * i + 48)]).collect(),
    })
}
