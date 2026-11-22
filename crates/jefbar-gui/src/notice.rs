//! NOTICE.md, source unique de la page Théorie : la notice est intégrée à la compilation,
//! découpée en chapitres et analysée (sous-ensemble de Markdown utilisé par la notice).

/// La notice, intégrée à l'exécutable à la compilation : une correction de NOTICE.md
/// est reprise par le logiciel à la compilation suivante.
pub const NOTICE: &str = include_str!("../../../NOTICE.md");

/// Chapitres de la page Théorie : libellé, titre de début (inclus), titre de fin (exclu).
pub const CHAPTER_BOUNDS: [(&str, &str, &str); 5] = [
    ("Statique", "# Partie B — Théorie", "## B.9 "),
    ("Instabilité", "## B.9 ", "## B.10 "),
    ("Dynamique", "## B.10 ", "## B.12 "),
    ("Exemples", "# Partie C", ""),
    ("Index", "## B.12 ", "---\n\n# Partie C"),
];

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Title(String),
    Sub(String),
    Para(String),
    Math(String),
    Item(Option<String>, String),
    Note(String, Vec<String>),
    Fold(String, Vec<Block>),
    Fig(String),
    Caption(String),
    Table(Vec<Vec<String>>),
}

/// Texte Markdown d'un chapitre (`None` si ses titres de borne sont introuvables).
pub fn chapter(i: usize) -> Option<&'static str> {
    let (_, start, end) = CHAPTER_BOUNDS.get(i)?;
    let a = find_heading(NOTICE, start)?;
    let rest = &NOTICE[a..];
    let b = if end.is_empty() { rest.len() } else { find_heading(rest, end)? };
    Some(&rest[..b])
}

/// Position d'un titre en début de ligne.
fn find_heading(text: &str, h: &str) -> Option<usize> {
    if text.starts_with(h) {
        return Some(0);
    }
    text.find(&format!("\n{h}")).map(|p| p + 1)
}

/// Élément de liste numérotée « 1. texte ».
fn numbered(line: &str) -> Option<(String, String)> {
    let (n, rest) = line.split_once(". ")?;
    (!n.is_empty() && n.len() <= 2 && n.chars().all(|c| c.is_ascii_digit())).then(|| (format!("{n}."), rest.to_string()))
}

/// Supprime les balises HTML simples (<b>, </b>, <sub>…) d'un texte.
fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

/// Analyse le sous-ensemble de Markdown de la notice.
pub fn parse(md: &str) -> Vec<Block> {
    let lines: Vec<&str> = md.lines().collect();
    let mut i = 0;
    parse_until(&lines, &mut i, false)
}

fn parse_until(lines: &[&str], i: &mut usize, in_fold: bool) -> Vec<Block> {
    let mut out = Vec::new();
    let mut para = String::new();
    let flush = |out: &mut Vec<Block>, para: &mut String| {
        if !para.trim().is_empty() {
            out.push(Block::Para(para.trim().to_string()));
        }
        para.clear();
    };
    while *i < lines.len() {
        let line = lines[*i];
        let t = line.trim();
        *i += 1;
        if t == "</details>" {
            flush(&mut out, &mut para);
            if in_fold {
                return out;
            }
        } else if t == "<details>" || t == "---" {
            flush(&mut out, &mut para);
        } else if let Some(sum) = t.strip_prefix("<summary>") {
            flush(&mut out, &mut para);
            let title = strip_tags(sum.trim_end_matches("</summary>"));
            let title = title.trim().trim_start_matches('▸').trim().to_string();
            let body = parse_until(lines, i, true);
            out.push(Block::Fold(title, body));
        } else if t == "$$" {
            flush(&mut out, &mut para);
            let mut tex = Vec::new();
            while *i < lines.len() && lines[*i].trim() != "$$" {
                tex.push(lines[*i]);
                *i += 1;
            }
            *i += 1;
            out.push(Block::Math(tex.join("\n").trim().to_string()));
        } else if let Some(h) = line.strip_prefix("### ") {
            flush(&mut out, &mut para);
            out.push(Block::Sub(h.trim().to_string()));
        } else if let Some(h) = line.strip_prefix("## ") {
            flush(&mut out, &mut para);
            out.push(Block::Title(h.trim().to_string()));
        } else if line.starts_with("# ") {
            flush(&mut out, &mut para);
        } else if let Some(n) = t.strip_prefix("> 📌 ") {
            flush(&mut out, &mut para);
            let title = n.trim().trim_matches('*').trim_start_matches("Notion clé — ").trim_end_matches('.').to_string();
            let mut paras: Vec<String> = vec![String::new()];
            while *i < lines.len() && (lines[*i].starts_with("> ") || lines[*i].trim() == ">") {
                let l = lines[*i];
                *i += 1;
                if l.trim() == ">" {
                    paras.push(String::new());
                } else {
                    let p = paras.last_mut().unwrap();
                    if !p.is_empty() {
                        p.push('\n');
                    }
                    p.push_str(&l[2..]);
                }
            }
            paras.retain(|p| !p.trim().is_empty());
            out.push(Block::Note(title, paras));
        } else if let Some(rest) = t.strip_prefix("![") {
            flush(&mut out, &mut para);
            let path = rest.split_once("](").map(|(_, p)| p.trim_end_matches(')')).unwrap_or("");
            let name = path.rsplit('/').next().unwrap_or(path);
            let name = name.split('.').next().unwrap_or(name);
            out.push(Block::Fig(name.to_string()));
        } else if t.starts_with("*Figure") && t.ends_with('*') && !t.starts_with("**") {
            flush(&mut out, &mut para);
            out.push(Block::Caption(t.trim_matches('*').to_string()));
        } else if t.starts_with('|') {
            flush(&mut out, &mut para);
            let cells: Vec<String> = t.trim_matches('|').split('|').map(|c| c.trim().to_string()).collect();
            if cells.iter().all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':')) {
                continue; // ligne de séparation
            }
            match out.last_mut() {
                Some(Block::Table(rows)) if lines.get(*i - 2).is_some_and(|p| p.trim().starts_with('|')) => rows.push(cells),
                _ => out.push(Block::Table(vec![cells])),
            }
        } else if let Some(b) = line.strip_prefix("- ") {
            flush(&mut out, &mut para);
            out.push(Block::Item(None, b.to_string()));
        } else if let Some((n, b)) = numbered(line) {
            flush(&mut out, &mut para);
            out.push(Block::Item(Some(n), b));
        } else if t.is_empty() {
            flush(&mut out, &mut para);
        } else {
            if !para.is_empty() {
                para.push(' ');
            }
            para.push_str(t);
        }
    }
    flush(&mut out, &mut para);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flatten(b: &[Block], out: &mut Vec<Block>) {
        for x in b {
            out.push(x.clone());
            if let Block::Fold(_, body) = x {
                flatten(body, out);
            }
        }
    }

    fn all_blocks() -> Vec<Block> {
        let mut v = Vec::new();
        for i in 0..CHAPTER_BOUNDS.len() {
            flatten(&parse(chapter(i).unwrap()), &mut v);
        }
        v
    }

    #[test]
    fn every_chapter_is_found_in_the_notice() {
        for (i, (name, start, _)) in CHAPTER_BOUNDS.iter().enumerate() {
            let c = chapter(i).unwrap_or_else(|| panic!("chapitre {name} : titre « {start} » introuvable dans NOTICE.md"));
            assert!(c.len() > 500, "chapitre {name} trop court");
        }
    }

    #[test]
    fn chapters_cover_parts_b_and_c_without_part_a() {
        let all: String = (0..CHAPTER_BOUNDS.len()).map(|i| chapter(i).unwrap()).collect();
        assert!(!all.contains("# Partie A"));
        for h in ["## B.1 ", "## B.8 ", "## B.9.", "## B.11 ", "## B.13 ", "## C.1 ", "## C.2 "] {
            assert!(all.contains(h), "{h} absent");
        }
    }

    #[test]
    fn display_math_blocks_are_all_kept() {
        let b_c = &NOTICE[NOTICE.find("# Partie B").unwrap()..];
        let expected = b_c.lines().filter(|l| l.trim() == "$$").count() / 2;
        let got = all_blocks().iter().filter(|b| matches!(b, Block::Math(_))).count();
        assert_eq!(got, expected);
    }

    #[test]
    fn every_formula_of_the_notice_is_understood() {
        for b in all_blocks() {
            if let Block::Math(tex) = b {
                if let Err(e) = crate::math::parse(&tex) {
                    panic!("formule non reconnue ({e:?}) :\n{tex}");
                }
            }
        }
    }

    #[test]
    fn details_become_folds_and_notes_become_notes() {
        let md = "Avant.\n\n<details>\n<summary><b>▸ Approfondir : test</b></summary>\n\nDedans.\n\n</details>\n\n\
                  > 📌 **Notion clé — essai.**\n> Ligne un.\n>\n> Ligne deux.\n";
        let b = parse(md);
        assert_eq!(b[0], Block::Para("Avant.".into()));
        assert_eq!(b[1], Block::Fold("Approfondir : test".into(), vec![Block::Para("Dedans.".into())]));
        assert_eq!(b[2], Block::Note("essai".into(), vec!["Ligne un.".into(), "Ligne deux.".into()]));
    }

    #[test]
    fn math_figures_tables_and_lists_are_recognised() {
        let md = "$$\n\\frac{a}{b}\n$$\n\n![x](docs/figures/fig_reperes.svg)\n\n*Figure B.1 — légende.*\n\n\
                  | a | b |\n|---|---|\n| 1 | 2 |\n\n- puce\n1. un\n### Sous-titre\n## Titre\n";
        let b = parse(md);
        assert_eq!(b[0], Block::Math("\\frac{a}{b}".into()));
        assert_eq!(b[1], Block::Fig("fig_reperes".into()));
        assert_eq!(b[2], Block::Caption("Figure B.1 — légende.".into()));
        assert_eq!(b[3], Block::Table(vec![vec!["a".into(), "b".into()], vec!["1".into(), "2".into()]]));
        assert_eq!(b[4], Block::Item(None, "puce".into()));
        assert_eq!(b[5], Block::Item(Some("1.".into()), "un".into()));
        assert_eq!(b[6], Block::Sub("Sous-titre".into()));
        assert_eq!(b[7], Block::Title("Titre".into()));
    }

    #[test]
    fn part_headings_are_not_shown() {
        assert!(!parse("# Partie B — Théorie\n\nTexte.").iter().any(|b| matches!(b, Block::Title(_) | Block::Sub(_))));
    }

    #[test]
    fn no_raw_html_or_unbalanced_markup_reaches_the_screen() {
        for b in all_blocks() {
            let t = format!("{b:?}");
            for tag in ["<details", "</details", "<summary", "<b>", "<sub>", "$$"] {
                assert!(!t.contains(tag), "{tag} dans {t}");
            }
        }
    }

    #[test]
    fn every_figure_cited_by_the_notice_is_embedded() {
        for b in all_blocks() {
            if let Block::Fig(f) = b {
                assert!(crate::theory::has_figure(&f), "figure {f} citée par la notice mais absente de assets/figures");
            }
        }
    }
}
