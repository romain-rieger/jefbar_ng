//! Opérations d'édition du modèle conservant la cohérence des numérotations.

use crate::model::*;

/// Supprime un nœud, les poutres qui y aboutissent et les charges associées.
/// Renvoie le nombre de poutres supprimées.
pub fn delete_node(m: &mut Model, i: usize) -> usize {
    let doomed: Vec<usize> = (0..m.beams.len()).filter(|&b| m.beams[b].a == i || m.beams[b].b == i).collect();
    for &b in doomed.iter().rev() {
        delete_beam(m, b);
    }
    m.nodes.remove(i);
    m.loads.nodal.retain(|l| l.node != i);
    for l in &mut m.loads.nodal {
        if l.node > i {
            l.node -= 1;
        }
    }
    for b in &mut m.beams {
        if b.a > i {
            b.a -= 1;
        }
        if b.b > i {
            b.b -= 1;
        }
    }
    doomed.len()
}

/// Supprime une poutre et ses charges réparties.
pub fn delete_beam(m: &mut Model, i: usize) {
    m.beams.remove(i);
    m.loads.distributed.retain(|d| d.beam != i);
    for d in &mut m.loads.distributed {
        if d.beam > i {
            d.beam -= 1;
        }
    }
}

pub fn delete_material(m: &mut Model, i: usize) -> Result<(), String> {
    if let Some(s) = m.sections.iter().position(|s| s.material == i) {
        return Err(format!("Le matériau {} est utilisé par la section {}.", i + 1, s + 1));
    }
    m.materials.remove(i);
    for s in &mut m.sections {
        if s.material > i {
            s.material -= 1;
        }
    }
    Ok(())
}

pub fn delete_section(m: &mut Model, i: usize) -> Result<(), String> {
    if let Some(b) = m.beams.iter().position(|b| b.section == i) {
        return Err(format!("La section {} est utilisée par la poutre {}.", i + 1, b + 1));
    }
    m.sections.remove(i);
    for b in &mut m.beams {
        if b.section > i {
            b.section -= 1;
        }
    }
    Ok(())
}

/// Discrétise la poutre `i` en insérant un nœud à la fraction `t` (0 < t < 1) de sa longueur.
/// La poutre `i` devient amont → nouveau nœud ; une nouvelle poutre (ajoutée en fin de liste)
/// relie le nouveau nœud à l'aval. Les charges réparties sont découpées. Renvoie l'indice du nouveau nœud.
pub fn split_beam(m: &mut Model, i: usize, t: f64) -> usize {
    let t = t.clamp(1e-6, 1.0 - 1e-6);
    let b = m.beams[i].clone();
    let (pa, pb) = (m.nodes[b.a].pos(), m.nodes[b.b].pos());
    let p: [f64; 3] = std::array::from_fn(|k| pa[k] + t * (pb[k] - pa[k]));
    m.nodes.push(Node::new(p[0], p[1], p[2]));
    let n = m.nodes.len() - 1;
    let mut second = b.clone();
    second.a = n;
    second.releases[0] = [false; 6];
    m.beams[i].b = n;
    m.beams[i].releases[1] = [false; 6];
    m.beams.push(second);
    let j = m.beams.len() - 1;
    let mut extra = Vec::new();
    for d in m.loads.distributed.iter_mut().filter(|d| d.beam == i) {
        let mid: [f64; 3] = std::array::from_fn(|k| d.start[k] + t * (d.end[k] - d.start[k]));
        extra.push(DistributedLoad { beam: j, start: mid, end: d.end });
        d.end = mid;
    }
    m.loads.distributed.extend(extra);
    n
}
