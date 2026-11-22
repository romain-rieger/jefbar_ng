//! Mise en page d'un sous-ensemble de LaTeX (les formules de NOTICE.md) et tracé dans egui.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Font {
    Italic,
    Roman,
    Bold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Ord,
    Bin,
    Rel,
    Punct,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delim {
    None,
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Bar,
    DoubleBar,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Sym { text: String, font: Font, class: Class },
    Row(Vec<Node>),
    Frac { num: Box<Node>, den: Box<Node>, small: bool },
    Scripts { base: Box<Node>, sub: Option<Box<Node>>, sup: Option<Box<Node>> },
    Sqrt(Box<Node>),
    Array { rows: Vec<Vec<Node>>, left: Delim, right: Delim, align_left: bool },
    Fenced { left: Delim, body: Box<Node>, right: Delim },
    BigDelim { delim: Delim, factor: f32 },
    Op { text: String, limits_below: bool },
    Space(f32),
    Boxed(Box<Node>),
    Accent { base: Box<Node>, dots: u8 },
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    Unknown(String),
    Syntax(String),
}

pub fn parse(src: &str) -> Result<Node, ParseError> {
    let mut p = Parser { s: src.chars().collect(), i: 0 };
    let r = p.row()?;
    p.skip_ws();
    if p.i < p.s.len() {
        return Err(ParseError::Syntax(format!("caractère inattendu « {} »", p.s[p.i])));
    }
    Ok(Node::Row(r))
}

fn sym(text: &str, font: Font, class: Class) -> Node {
    Node::Sym { text: text.to_string(), font, class }
}

/// Commandes symboles : (texte, classe, police).
fn symbol(name: &str) -> Option<(&'static str, Class, Font)> {
    use Class::*;
    use Font::*;
    Some(match name {
        "alpha" => ("α", Ord, Italic),
        "beta" => ("β", Ord, Italic),
        "gamma" => ("γ", Ord, Italic),
        "delta" => ("δ", Ord, Italic),
        "Delta" => ("Δ", Ord, Roman),
        "varepsilon" | "epsilon" => ("ε", Ord, Italic),
        "theta" => ("θ", Ord, Italic),
        "lambda" => ("λ", Ord, Italic),
        "Lambda" => ("Λ", Ord, Roman),
        "mu" => ("μ", Ord, Italic),
        "nu" => ("ν", Ord, Italic),
        "xi" => ("ξ", Ord, Italic),
        "pi" => ("π", Ord, Italic),
        "Pi" => ("Π", Ord, Roman),
        "rho" => ("ρ", Ord, Italic),
        "sigma" => ("σ", Ord, Italic),
        "tau" => ("τ", Ord, Italic),
        "varphi" | "phi" => ("φ", Ord, Italic),
        "psi" => ("ψ", Ord, Italic),
        "omega" => ("ω", Ord, Italic),
        "Omega" => ("Ω", Ord, Roman),
        "partial" => ("∂", Ord, Roman),
        "infty" => ("∞", Ord, Roman),
        "wedge" => ("∧", Bin, Roman),
        "times" => ("×", Bin, Roman),
        "cdot" => ("·", Bin, Roman),
        "pm" => ("±", Bin, Roman),
        "Rightarrow" => ("⇒", Rel, Roman),
        "Longleftrightarrow" | "Leftrightarrow" | "iff" => ("⇔", Rel, Roman),
        "rightarrow" | "to" => ("→", Rel, Roman),
        "leftarrow" => ("←", Rel, Roman),
        "le" | "leq" => ("≤", Rel, Roman),
        "ge" | "geq" => ("≥", Rel, Roman),
        "neq" => ("≠", Rel, Roman),
        "approx" => ("≈", Rel, Roman),
        "ll" => ("≪", Rel, Roman),
        "gg" => ("≫", Rel, Roman),
        "parallel" => ("∥", Rel, Roman),
        "forall" => ("∀", Ord, Roman),
        "lVert" | "rVert" | "Vert" => ("‖", Ord, Roman),
        "cos" => ("cos", Ord, Roman),
        "sin" => ("sin", Ord, Roman),
        "tan" => ("tan", Ord, Roman),
        "exp" => ("exp", Ord, Roman),
        "ln" => ("ln", Ord, Roman),
        _ => return None,
    })
}

fn space(name: &str) -> Option<f32> {
    Some(match name {
        "," => 0.17,
        ":" | ">" => 0.22,
        ";" => 0.28,
        "!" => -0.17,
        " " => 0.25,
        "quad" => 1.0,
        "qquad" => 2.0,
        _ => return None,
    })
}

fn char_class(c: char) -> Class {
    match c {
        '=' | '<' | '>' => Class::Rel,
        '+' | '-' | '−' | '*' => Class::Bin,
        ',' | ';' => Class::Punct,
        _ => Class::Ord,
    }
}

struct Parser {
    s: Vec<char>,
    i: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }

    fn skip_ws(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.i += 1;
        }
    }

    /// Nom de commande après une barre oblique (déjà consommée).
    fn cmd_name(&mut self) -> Result<String, ParseError> {
        let start = self.i;
        while self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
            self.i += 1;
        }
        if self.i == start {
            let c = self.peek().ok_or_else(|| ParseError::Syntax("barre oblique finale".into()))?;
            self.i += 1;
            return Ok(c.to_string());
        }
        Ok(self.s[start..self.i].iter().collect())
    }

    /// Regarde la commande suivante sans la consommer.
    fn peek_cmd(&self) -> Option<String> {
        if self.peek() != Some('\\') {
            return None;
        }
        let mut j = self.i + 1;
        let start = j;
        while self.s.get(j).is_some_and(|c| c.is_ascii_alphabetic()) {
            j += 1;
        }
        if j == start {
            return self.s.get(j).map(|c| c.to_string());
        }
        Some(self.s[start..j].iter().collect())
    }

    fn expect(&mut self, c: char) -> Result<(), ParseError> {
        self.skip_ws();
        if self.peek() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(ParseError::Syntax(format!("« {c} » attendu")))
        }
    }

    /// Argument entre accolades (contenu brut).
    fn raw_group(&mut self) -> Result<String, ParseError> {
        self.expect('{')?;
        let start = self.i;
        let mut depth = 1;
        while let Some(c) = self.peek() {
            self.i += 1;
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(self.s[start..self.i - 1].iter().collect());
                    }
                }
                _ => {}
            }
        }
        Err(ParseError::Syntax("accolade non fermée".into()))
    }

    /// Argument : groupe {…} ou atome seul.
    fn arg(&mut self) -> Result<Node, ParseError> {
        self.skip_ws();
        if self.peek() == Some('{') {
            self.i += 1;
            let r = self.row()?;
            self.expect('}')?;
            return Ok(group(r));
        }
        self.atom()?.ok_or_else(|| ParseError::Syntax("argument manquant".into()))
    }

    /// Suite d'atomes jusqu'à « } », « & », « \\ », \right, \end ou la fin.
    fn row(&mut self) -> Result<Vec<Node>, ParseError> {
        let mut out: Vec<Node> = Vec::new();
        loop {
            self.skip_ws();
            match self.peek() {
                None | Some('}') | Some('&') => break,
                Some('\\') => {
                    if let Some(c) = self.peek_cmd() {
                        if c == "\\" || c == "right" || c == "end" {
                            break;
                        }
                    }
                }
                Some('^') | Some('_') => {
                    let is_sup = self.peek() == Some('^');
                    self.i += 1;
                    let script = self.arg()?;
                    let base = out.pop().unwrap_or(Node::Row(vec![]));
                    let node = match base {
                        Node::Scripts { base, sub, sup } => {
                            if is_sup {
                                Node::Scripts { base, sub, sup: Some(Box::new(script)) }
                            } else {
                                Node::Scripts { base, sub: Some(Box::new(script)), sup }
                            }
                        }
                        b => {
                            if is_sup {
                                Node::Scripts { base: Box::new(b), sub: None, sup: Some(Box::new(script)) }
                            } else {
                                Node::Scripts { base: Box::new(b), sub: Some(Box::new(script)), sup: None }
                            }
                        }
                    };
                    out.push(node);
                    continue;
                }
                _ => {}
            }
            match self.atom()? {
                Some(n) => out.push(n),
                None => break,
            }
        }
        Ok(out)
    }

    fn atom(&mut self) -> Result<Option<Node>, ParseError> {
        self.skip_ws();
        let Some(c) = self.peek() else { return Ok(None) };
        match c {
            '{' => {
                self.i += 1;
                let r = self.row()?;
                self.expect('}')?;
                // {,} : virgule décimale
                if let [Node::Sym { text, font, .. }] = r.as_slice() {
                    if text == "," {
                        return Ok(Some(sym(",", *font, Class::Ord)));
                    }
                }
                Ok(Some(group(r)))
            }
            '\\' => {
                self.i += 1;
                let name = self.cmd_name()?;
                self.command(&name).map(Some)
            }
            '\'' => {
                self.i += 1;
                Ok(Some(sym("′", Font::Roman, Class::Ord)))
            }
            '-' => {
                self.i += 1;
                Ok(Some(sym("−", Font::Roman, Class::Bin)))
            }
            c if c.is_alphabetic() => {
                self.i += 1;
                Ok(Some(sym(&c.to_string(), Font::Italic, Class::Ord)))
            }
            c => {
                self.i += 1;
                Ok(Some(sym(&c.to_string(), Font::Roman, char_class(c))))
            }
        }
    }

    fn delim(&mut self, left: bool) -> Result<Delim, ParseError> {
        self.skip_ws();
        let c = self.peek().ok_or_else(|| ParseError::Syntax("délimiteur manquant".into()))?;
        self.i += 1;
        Ok(match c {
            '(' => Delim::LParen,
            ')' => Delim::RParen,
            '[' => Delim::LBracket,
            ']' => Delim::RBracket,
            '|' => Delim::Bar,
            '.' => Delim::None,
            '\\' => {
                let n = self.cmd_name()?;
                match n.as_str() {
                    "{" => Delim::LBrace,
                    "}" => Delim::RBrace,
                    "lVert" | "rVert" | "Vert" | "|" => Delim::DoubleBar,
                    _ => return Err(ParseError::Unknown(n)),
                }
            }
            _ => return Err(ParseError::Syntax(format!("délimiteur « {c} »{}", if left { " ouvrant" } else { "" }))),
        })
    }

    fn command(&mut self, name: &str) -> Result<Node, ParseError> {
        if let Some((t, class, font)) = symbol(name) {
            return Ok(sym(t, font, class));
        }
        if let Some(em) = space(name) {
            return Ok(Node::Space(em));
        }
        Ok(match name {
            "frac" | "dfrac" | "tfrac" => {
                let num = self.arg()?;
                let den = self.arg()?;
                Node::Frac { num: Box::new(num), den: Box::new(den), small: name == "tfrac" }
            }
            "sqrt" => Node::Sqrt(Box::new(self.arg()?)),
            "boxed" => Node::Boxed(Box::new(self.arg()?)),
            "ddot" => Node::Accent { base: Box::new(self.arg()?), dots: 2 },
            "dot" => Node::Accent { base: Box::new(self.arg()?), dots: 1 },
            "mathbf" | "boldsymbol" => restyle(self.arg()?, Font::Bold),
            "mathrm" => restyle(self.arg()?, Font::Roman),
            "text" | "operatorname" => sym(&self.raw_group()?, Font::Roman, Class::Ord),
            "displaystyle" | "textstyle" => Node::Space(0.0),
            "int" => Node::Op { text: "∫".into(), limits_below: false },
            "sum" => Node::Op { text: "Σ".into(), limits_below: true },
            "min" | "max" | "lim" => Node::Op { text: name.into(), limits_below: true },
            "%" | "&" | "#" | "_" | "$" => sym(name, Font::Roman, Class::Ord),
            "{" => sym("{", Font::Roman, Class::Ord),
            "}" => sym("}", Font::Roman, Class::Ord),
            "|" => sym("‖", Font::Roman, Class::Ord),
            "left" => {
                let left = self.delim(true)?;
                let body = self.row()?;
                self.skip_ws();
                if self.peek_cmd().as_deref() != Some("right") {
                    return Err(ParseError::Syntax("\\right manquant".into()));
                }
                self.i += 1;
                self.cmd_name()?;
                let right = self.delim(false)?;
                Node::Fenced { left, body: Box::new(group(body)), right }
            }
            "big" | "Big" | "bigg" | "Bigg" => {
                let factor = match name {
                    "big" => 1.2,
                    "Big" => 1.6,
                    "bigg" => 2.0,
                    _ => 2.4,
                };
                Node::BigDelim { delim: self.delim(true)?, factor }
            }
            "begin" => {
                let env = self.raw_group()?;
                let (left, right, align_left) = match env.as_str() {
                    "pmatrix" => (Delim::LParen, Delim::RParen, false),
                    "bmatrix" => (Delim::LBracket, Delim::RBracket, false),
                    "matrix" => (Delim::None, Delim::None, false),
                    "cases" => (Delim::LBrace, Delim::None, true),
                    _ => return Err(ParseError::Unknown(format!("begin{{{env}}}"))),
                };
                let mut rows: Vec<Vec<Node>> = vec![vec![]];
                loop {
                    let cell = self.row()?;
                    rows.last_mut().unwrap().push(group(cell));
                    self.skip_ws();
                    match self.peek() {
                        Some('&') => {
                            self.i += 1;
                        }
                        Some('\\') => {
                            let c = self.peek_cmd();
                            self.i += 1;
                            self.cmd_name()?;
                            match c.as_deref() {
                                Some("\\") => {
                                    // espacement optionnel « \\[2pt] » : ignoré
                                    self.skip_ws();
                                    if self.peek() == Some('[') {
                                        while let Some(c) = self.peek() {
                                            self.i += 1;
                                            if c == ']' {
                                                break;
                                            }
                                        }
                                    }
                                    rows.push(vec![]);
                                }
                                Some("end") => {
                                    let e = self.raw_group()?;
                                    if e != env {
                                        return Err(ParseError::Syntax(format!("\\end{{{e}}} au lieu de \\end{{{env}}}")));
                                    }
                                    break;
                                }
                                _ => return Err(ParseError::Syntax("environnement mal fermé".into())),
                            }
                        }
                        _ => return Err(ParseError::Syntax(format!("\\end{{{env}}} manquant"))),
                    }
                }
                // ligne vide finale éventuelle (\\ avant \end)
                if rows.len() > 1 && rows.last().is_some_and(|r| r.iter().all(|c| matches!(c, Node::Row(v) if v.is_empty()))) {
                    rows.pop();
                }
                Node::Array { rows, left, right, align_left }
            }
            _ => return Err(ParseError::Unknown(name.to_string())),
        })
    }
}

/// Un groupe d'un seul élément est remplacé par cet élément.
fn group(mut r: Vec<Node>) -> Node {
    if r.len() == 1 {
        r.pop().unwrap()
    } else {
        Node::Row(r)
    }
}

fn restyle(n: Node, f: Font) -> Node {
    match n {
        Node::Sym { text, class, .. } => Node::Sym { text, font: f, class },
        Node::Row(v) => Node::Row(v.into_iter().map(|x| restyle(x, f)).collect()),
        Node::Scripts { base, sub, sup } => Node::Scripts { base: Box::new(restyle(*base, f)), sub, sup },
        other => other,
    }
}

/// Mesure de la largeur d'un texte (police réelle dans l'interface, approchée dans les tests).
pub trait Measure {
    fn width(&self, text: &str, size: f32, font: Font) -> f32;
}

#[derive(Debug, Clone, PartialEq)]
pub enum Prim {
    Text { x: f32, y: f32, text: String, size: f32, font: Font },
    Line { a: (f32, f32), b: (f32, f32), width: f32 },
    Poly { pts: Vec<(f32, f32)>, width: f32 },
    Dot { x: f32, y: f32, r: f32 },
}

/// Boîte mise en page : origine sur la ligne de base à gauche, y vers le bas.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LBox {
    pub w: f32,
    pub asc: f32,
    pub desc: f32,
    pub prims: Vec<Prim>,
}

pub fn layout(node: &Node, size: f32, m: &dyn Measure) -> LBox {
    Layout { m, base: size }.node(node, size, 0)
}

/// Mise en page sur une ou plusieurs lignes : une formule plus large que `max_w` est coupée
/// aux grands espaces de premier niveau (\quad, \qquad), qui séparent les relations.
pub fn layout_lines(node: &Node, size: f32, max_w: f32, m: &dyn Measure) -> Vec<LBox> {
    let full = layout(node, size, m);
    let Node::Row(items) = node else { return vec![full] };
    if full.w <= max_w {
        return vec![full];
    }
    // segments séparés par les grands espaces
    let mut segs: Vec<Vec<Node>> = vec![vec![]];
    for n in items {
        match n {
            Node::Space(em) if *em >= 1.0 => segs.push(vec![]),
            other => segs.last_mut().unwrap().push(other.clone()),
        }
    }
    segs.retain(|s| !s.is_empty());
    if segs.len() < 2 {
        return vec![full];
    }
    let mut lines: Vec<Vec<Node>> = vec![];
    for seg in segs {
        if let Some(cur) = lines.last_mut() {
            let mut trial = cur.clone();
            trial.push(Node::Space(1.0));
            trial.extend(seg.iter().cloned());
            if layout(&Node::Row(trial.clone()), size, m).w <= max_w {
                *cur = trial;
                continue;
            }
        }
        lines.push(seg);
    }
    lines.into_iter().map(|l| layout(&Node::Row(l), size, m)).collect()
}

const ASC: f32 = 0.70; // hauteur des glyphes au-dessus de la ligne de base (en em)
const DESC: f32 = 0.22; // profondeur sous la ligne de base (en em)
const AXIS: f32 = 0.25; // axe mathématique (trait de fraction, centre des délimiteurs)

struct Layout<'a> {
    m: &'a dyn Measure,
    base: f32,
}

fn shift(prims: Vec<Prim>, dx: f32, dy: f32) -> impl Iterator<Item = Prim> {
    prims.into_iter().map(move |p| match p {
        Prim::Text { x, y, text, size, font } => Prim::Text { x: x + dx, y: y + dy, text, size, font },
        Prim::Line { a, b, width } => Prim::Line { a: (a.0 + dx, a.1 + dy), b: (b.0 + dx, b.1 + dy), width },
        Prim::Poly { pts, width } => Prim::Poly { pts: pts.into_iter().map(|(x, y)| (x + dx, y + dy)).collect(), width },
        Prim::Dot { x, y, r } => Prim::Dot { x: x + dx, y: y + dy, r },
    })
}

impl LBox {
    /// Ajoute la boîte `b` avec son origine en (dx, dy) ; dy > 0 vers le bas.
    fn place(&mut self, b: LBox, dx: f32, dy: f32) {
        self.asc = self.asc.max(b.asc - dy);
        self.desc = self.desc.max(b.desc + dy);
        self.w = self.w.max(dx + b.w);
        self.prims.extend(shift(b.prims, dx, dy));
    }
}

impl Layout<'_> {
    fn script_size(&self, size: f32) -> f32 {
        (size * 0.72).max(self.base * 0.5)
    }

    fn text(&self, t: &str, size: f32, font: Font) -> LBox {
        LBox {
            w: self.m.width(t, size, font),
            asc: ASC * size,
            desc: DESC * size,
            prims: vec![Prim::Text { x: 0.0, y: 0.0, text: t.to_string(), size, font }],
        }
    }

    fn node(&self, n: &Node, size: f32, level: u8) -> LBox {
        match n {
            Node::Sym { text, font, .. } => self.text(text, size, *font),
            Node::Row(v) => self.row(v, size, level),
            Node::Space(em) => LBox { w: em * size, ..Default::default() },
            Node::Frac { num, den, small } => self.frac(num, den, *small, size, level),
            Node::Scripts { base, sub, sup } => self.scripts(base, sub.as_deref(), sup.as_deref(), size, level),
            Node::Sqrt(b) => self.sqrt(b, size, level),
            Node::Array { rows, left, right, align_left } => self.array(rows, *left, *right, *align_left, size, level),
            Node::Fenced { left, body, right } => {
                let b = self.node(body, size, level);
                let ext = (b.asc - AXIS * size).max(b.desc + AXIS * size).max(0.6 * size) + 0.08 * size;
                self.fence(b, *left, *right, ext, size)
            }
            Node::BigDelim { delim, factor } => {
                let ext = 0.5 * factor * size;
                let mut out = LBox::default();
                let w = delim_width(*delim, size);
                out.prims = draw_delim(*delim, 0.05 * size, w, -AXIS * size - ext, -AXIS * size + ext, size);
                out.w = w + 0.1 * size;
                out.asc = AXIS * size + ext;
                out.desc = ext - AXIS * size;
                out
            }
            Node::Op { text, limits_below } => {
                if *limits_below {
                    self.text(text, size, Font::Roman)
                } else {
                    // intégrale : glyphe agrandi, centré sur l'axe
                    let big = 1.55 * size;
                    let mut b = self.text(text, big, Font::Roman);
                    let dy = (ASC * big - DESC * big) / 2.0 - AXIS * size;
                    b.prims = shift(b.prims, 0.0, dy).collect();
                    b.asc -= dy;
                    b.desc += dy;
                    b.w += 0.08 * size;
                    b
                }
            }
            Node::Boxed(inner) => {
                let b = self.node(inner, size, level);
                let pad = 0.3 * size;
                let (x0, x1, y0, y1) = (0.0, b.w + 2.0 * pad, -(b.asc + pad), b.desc + pad);
                let mut out = LBox::default();
                out.place(b, pad, 0.0);
                out.prims.push(Prim::Poly { pts: vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)], width: 0.05 * size });
                out.w = x1;
                out.asc = -y0;
                out.desc = y1;
                out
            }
            Node::Accent { base, dots } => {
                let mut b = self.node(base, size, level);
                let y = -(b.asc + 0.12 * size);
                let cx = b.w / 2.0 + 0.05 * size;
                let r = 0.05 * size;
                if *dots == 1 {
                    b.prims.push(Prim::Dot { x: cx, y, r });
                } else {
                    b.prims.push(Prim::Dot { x: cx - 0.13 * size, y, r });
                    b.prims.push(Prim::Dot { x: cx + 0.13 * size, y, r });
                }
                b.asc += 0.2 * size;
                b
            }
        }
    }

    fn row(&self, v: &[Node], size: f32, level: u8) -> LBox {
        let mut out = LBox::default();
        let mut x = 0.0;
        let tight = level >= 2;
        let mut prev: Option<Class> = None;
        let mut prev_text: Option<String> = None;
        for n in v {
            let class = match n {
                Node::Sym { class, .. } => *class,
                _ => Class::Ord,
            };
            // un opérateur binaire en tête ou après une relation est unaire
            let after_open = matches!(prev_text.as_deref(), Some("(") | Some("[") | Some("{"));
            let class = if class == Class::Bin && (after_open || matches!(prev, None | Some(Class::Bin) | Some(Class::Rel) | Some(Class::Punct))) {
                Class::Ord
            } else {
                class
            };
            let gap = if tight {
                0.0
            } else {
                match class {
                    Class::Rel => 0.28,
                    Class::Bin => 0.22,
                    _ => 0.0,
                }
            } * size;
            if prev.is_some() {
                x += gap;
            }
            let b = self.node(n, size, level);
            let w = b.w;
            out.place(b, x, 0.0);
            x += w;
            x += if tight {
                0.0
            } else {
                match class {
                    Class::Rel => 0.28,
                    Class::Bin => 0.22,
                    Class::Punct => 0.17,
                    Class::Ord => 0.0,
                }
            } * size;
            prev = Some(class);
            prev_text = match n {
                Node::Sym { text, .. } => Some(text.clone()),
                _ => None,
            };
        }
        // pas d'espace en fin de ligne
        out.w = out.w.max(0.0);
        if out.prims.is_empty() {
            out.w = x.max(0.0);
        }
        out
    }

    fn frac(&self, num: &Node, den: &Node, small: bool, size: f32, level: u8) -> LBox {
        let cs = if small || level >= 1 { self.script_size(size).max(size * 0.8) } else { size };
        let cl = if small { level + 2 } else { level + 1 };
        let n = self.node(num, cs, cl);
        let d = self.node(den, cs, cl);
        let t = 0.05 * size;
        let gap = 0.14 * size;
        let pad = 0.1 * size;
        let w = n.w.max(d.w) + 2.0 * pad;
        let axis = -AXIS * size;
        let yn = axis - t / 2.0 - gap - n.desc;
        let yd = axis + t / 2.0 + gap + d.asc;
        let mut out = LBox::default();
        let (nw, dw) = (n.w, d.w);
        out.place(n, (w - nw) / 2.0, yn);
        out.place(d, (w - dw) / 2.0, yd);
        out.prims.push(Prim::Line { a: (0.0, axis), b: (w, axis), width: t });
        out.w = w + 0.06 * size;
        out
    }

    fn scripts(&self, base: &Node, sub: Option<&Node>, sup: Option<&Node>, size: f32, level: u8) -> LBox {
        let b = self.node(base, size, level);
        let ss = self.script_size(size);
        let sb = sub.map(|s| self.node(s, ss, level + 2));
        let sp = sup.map(|s| self.node(s, ss, level + 2));
        let mut out = LBox::default();
        let bw = b.w;
        let (basc, bdesc) = (b.asc, b.desc);
        if matches!(base, Node::Op { limits_below: true, .. }) {
            // limites sous / sur l'opérateur
            let w = bw.max(sb.as_ref().map_or(0.0, |x| x.w)).max(sp.as_ref().map_or(0.0, |x| x.w));
            out.place(b, (w - bw) / 2.0, 0.0);
            if let Some(s) = sb {
                let dy = bdesc + 0.08 * size + s.asc;
                let sw = s.w;
                out.place(s, (w - sw) / 2.0, dy);
            }
            if let Some(s) = sp {
                let dy = -(basc + 0.08 * size + s.desc);
                let sw = s.w;
                out.place(s, (w - sw) / 2.0, dy);
            }
            return out;
        }
        let is_int = matches!(base, Node::Op { limits_below: false, .. });
        out.place(b, 0.0, 0.0);
        let mut w = bw;
        let up = if is_int { basc - 0.55 * ss } else { (basc - 0.33 * size).max(0.36 * size) };
        let down = if is_int { bdesc - 0.15 * ss } else { (bdesc).max(0.16 * size) + if sp.is_some() { 0.08 * size } else { 0.0 } };
        let x0 = bw + 0.03 * size;
        if let Some(s) = sp {
            w = w.max(x0 + s.w);
            out.place(s, x0, -up);
        }
        if let Some(s) = sb {
            let xs = if is_int { x0 - 0.25 * size } else { x0 };
            w = w.max(xs + s.w);
            out.place(s, xs, down);
        }
        out.w = w + 0.04 * size;
        out
    }

    fn sqrt(&self, inner: &Node, size: f32, level: u8) -> LBox {
        let b = self.node(inner, size, level);
        let top = -(b.asc + 0.14 * size);
        let bottom = b.desc + 0.02 * size;
        let h = bottom - top;
        let sw = 0.55 * size;
        let mut out = LBox::default();
        let bw = b.w;
        out.place(b, sw + 0.05 * size, 0.0);
        out.prims.push(Prim::Poly {
            pts: vec![
                (0.0, bottom - 0.42 * h),
                (0.12 * size, bottom - 0.5 * h),
                (0.28 * size, bottom),
                (sw, top),
                (sw + bw + 0.12 * size, top),
            ],
            width: 0.05 * size,
        });
        out.asc = out.asc.max(-top + 0.03 * size);
        out.w = sw + bw + 0.18 * size;
        out
    }

    fn array(&self, rows: &[Vec<Node>], left: Delim, right: Delim, align_left: bool, size: f32, level: u8) -> LBox {
        let cells: Vec<Vec<LBox>> = rows.iter().map(|r| r.iter().map(|c| self.node(c, size, level)).collect()).collect();
        let ncol = cells.iter().map(Vec::len).max().unwrap_or(0);
        let mut colw = vec![0.0f32; ncol];
        for r in &cells {
            for (j, c) in r.iter().enumerate() {
                colw[j] = colw[j].max(c.w);
            }
        }
        let row_gap = 0.28 * size;
        let col_gap = if align_left { 1.2 } else { 0.9 } * size;
        let heights: Vec<(f32, f32)> = cells
            .iter()
            .map(|r| {
                let a = r.iter().map(|c| c.asc).fold(ASC * size, f32::max);
                let d = r.iter().map(|c| c.desc).fold(DESC * size, f32::max);
                (a, d)
            })
            .collect();
        let total: f32 = heights.iter().map(|(a, d)| a + d).sum::<f32>() + row_gap * (heights.len().saturating_sub(1)) as f32;
        let mut body = LBox::default();
        let mut y = -AXIS * size - total / 2.0;
        for (r, (a, d)) in cells.into_iter().zip(heights) {
            y += a;
            let mut x = 0.0;
            for (j, c) in r.into_iter().enumerate() {
                let cw = c.w;
                let dx = if align_left { x } else { x + (colw[j] - cw) / 2.0 };
                body.place(c, dx, y);
                x += colw[j] + col_gap;
            }
            y += d + row_gap;
        }
        body.w = colw.iter().sum::<f32>() + col_gap * (ncol.saturating_sub(1)) as f32;
        body.asc = AXIS * size + total / 2.0;
        body.desc = total / 2.0 - AXIS * size;
        let ext = total / 2.0 + 0.06 * size;
        self.fence(body, left, right, ext, size)
    }

    /// Entoure `body` de délimiteurs de demi-hauteur `ext` autour de l'axe.
    fn fence(&self, body: LBox, left: Delim, right: Delim, ext: f32, size: f32) -> LBox {
        let top = -AXIS * size - ext;
        let bottom = -AXIS * size + ext;
        let pad = 0.12 * size;
        let lw = delim_width(left, size);
        let rw = delim_width(right, size);
        let mut out = LBox::default();
        out.prims.extend(draw_delim(left, 0.04 * size, lw, top, bottom, size));
        let x = if left == Delim::None { 0.0 } else { lw + pad };
        let bw = body.w;
        out.place(body, x, 0.0);
        let xr = x + bw + if right == Delim::None { 0.0 } else { pad };
        out.prims.extend(draw_delim(right, xr, rw, top, bottom, size));
        out.w = xr + if right == Delim::None { 0.0 } else { rw + 0.06 * size };
        if left != Delim::None || right != Delim::None {
            out.asc = out.asc.max(-top);
            out.desc = out.desc.max(bottom);
        }
        out
    }
}

fn delim_width(d: Delim, size: f32) -> f32 {
    match d {
        Delim::None => 0.0,
        Delim::Bar => 0.12 * size,
        Delim::DoubleBar => 0.25 * size,
        Delim::LBrace | Delim::RBrace => 0.42 * size,
        _ => 0.32 * size,
    }
}

/// Délimiteur extensible tracé entre `top` et `bottom`, dans la bande [x, x + w].
fn draw_delim(d: Delim, x: f32, w: f32, top: f32, bottom: f32, size: f32) -> Vec<Prim> {
    let lw = 0.055 * size;
    let h = bottom - top;
    let mid = (top + bottom) / 2.0;
    match d {
        Delim::None => vec![],
        Delim::LParen | Delim::RParen => {
            let n = 24;
            let pts = (0..=n)
                .map(|k| {
                    let t = k as f32 / n as f32;
                    let bulge = (std::f32::consts::PI * t).sin();
                    let px = if d == Delim::LParen { x + w - 0.05 * size - (w - 0.1 * size) * bulge } else { x + 0.05 * size + (w - 0.1 * size) * bulge };
                    (px, top + h * t)
                })
                .collect();
            vec![Prim::Poly { pts, width: lw }]
        }
        Delim::LBracket => vec![Prim::Poly { pts: vec![(x + w, top), (x + 0.08 * size, top), (x + 0.08 * size, bottom), (x + w, bottom)], width: lw }],
        Delim::RBracket => vec![Prim::Poly { pts: vec![(x, top), (x + w - 0.08 * size, top), (x + w - 0.08 * size, bottom), (x, bottom)], width: lw }],
        Delim::Bar => vec![Prim::Line { a: (x + w / 2.0, top), b: (x + w / 2.0, bottom), width: lw }],
        Delim::DoubleBar => vec![
            Prim::Line { a: (x + 0.06 * size, top), b: (x + 0.06 * size, bottom), width: lw },
            Prim::Line { a: (x + w - 0.06 * size, top), b: (x + w - 0.06 * size, bottom), width: lw },
        ],
        Delim::LBrace | Delim::RBrace => {
            let (o, i, tip) = if d == Delim::LBrace { (x + w, x + w / 2.0, x) } else { (x, x + w / 2.0, x + w) };
            let q = 0.12 * size;
            vec![Prim::Poly {
                pts: vec![(o, top), (i, top + q), (i, mid - q), (tip, mid), (i, mid + q), (i, bottom - q), (o, bottom)],
                width: lw,
            }]
        }
    }
}


// ------------------------------------------------------------------ rendu egui

use eframe::egui;

/// Glyphes absents d'Inter, pris dans JetBrains Mono (police à chasse fixe de l'interface).
const MONO_GLYPHS: [&str; 5] = ["∥", "≪", "≫", "∧", "∀"];

fn font_id(text: &str, size: f32, font: Font) -> egui::FontId {
    if MONO_GLYPHS.contains(&text) {
        return egui::FontId::monospace(size);
    }
    match font {
        Font::Bold => crate::theme::semibold(size),
        _ => egui::FontId::proportional(size),
    }
}

fn job(text: &str, size: f32, font: Font, color: egui::Color32) -> egui::text::LayoutJob {
    let mut j = egui::text::LayoutJob::default();
    j.append(
        text,
        0.0,
        egui::TextFormat { font_id: font_id(text, size, font), color, italics: font == Font::Italic, ..Default::default() },
    );
    j
}

/// Mesure avec les polices réelles de l'interface.
pub struct FontMeasure<'a>(pub &'a egui::Context);

impl Measure for FontMeasure<'_> {
    fn width(&self, text: &str, size: f32, font: Font) -> f32 {
        let g = self.0.fonts(|f| f.layout_job(job(text, size, font, egui::Color32::WHITE)));
        g.rect.width()
    }
}

/// Trace la boîte `b` avec sa ligne de base partant de `origin`.
pub fn paint(painter: &egui::Painter, origin: egui::Pos2, b: &LBox, color: egui::Color32) {
    let ctx = painter.ctx();
    let p = |x: f32, y: f32| egui::pos2(origin.x + x, origin.y + y);
    for prim in &b.prims {
        match prim {
            Prim::Text { x, y, text, size, font } => {
                let g = ctx.fonts(|f| f.layout_job(job(text, *size, *font, color)));
                let base = g.rows.first().and_then(|r| r.glyphs.first()).map_or(0.8 * size, |gl| gl.pos.y);
                painter.galley(p(*x, *y - base), g, color);
            }
            Prim::Line { a, b, width } => {
                painter.line_segment([p(a.0, a.1), p(b.0, b.1)], egui::Stroke::new(*width, color));
            }
            Prim::Poly { pts, width } => {
                let pts: Vec<egui::Pos2> = pts.iter().map(|(x, y)| p(*x, *y)).collect();
                painter.add(egui::Shape::line(pts, egui::Stroke::new(*width, color)));
            }
            Prim::Dot { x, y, r } => {
                painter.circle_filled(p(*x, *y), *r, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mesure approchée : 0,55 em par caractère.
    struct Fake;
    impl Measure for Fake {
        fn width(&self, text: &str, size: f32, _font: Font) -> f32 {
            0.55 * size * text.chars().count() as f32
        }
    }

    fn row(n: &Node) -> &Vec<Node> {
        match n {
            Node::Row(v) => v,
            _ => panic!("pas une ligne : {n:?}"),
        }
    }

    // ---------------- analyse

    #[test]
    fn letters_are_italic_digits_roman() {
        let n = parse("x2").unwrap();
        let r = row(&n);
        assert_eq!(r[0], Node::Sym { text: "x".into(), font: Font::Italic, class: Class::Ord });
        assert_eq!(r[1], Node::Sym { text: "2".into(), font: Font::Roman, class: Class::Ord });
    }

    #[test]
    fn relations_and_binary_operators_are_classified() {
        let n = parse("a = b + c \\Rightarrow d").unwrap();
        let classes: Vec<Class> = row(&n)
            .iter()
            .map(|x| match x {
                Node::Sym { class, .. } => *class,
                _ => panic!(),
            })
            .collect();
        assert_eq!(classes, vec![Class::Ord, Class::Rel, Class::Ord, Class::Bin, Class::Ord, Class::Rel, Class::Ord]);
    }

    #[test]
    fn greek_letters_map_to_unicode() {
        let n = parse("\\theta\\varphi\\Pi").unwrap();
        let t: String = row(&n)
            .iter()
            .map(|x| match x {
                Node::Sym { text, .. } => text.clone(),
                _ => panic!(),
            })
            .collect();
        assert_eq!(t, "θφΠ");
    }

    #[test]
    fn fraction_has_numerator_and_denominator() {
        let n = parse("\\frac{a}{b}").unwrap();
        assert!(matches!(&row(&n)[0], Node::Frac { small: false, .. }));
        assert!(matches!(&row(&parse("\\tfrac12").unwrap())[0], Node::Frac { small: true, .. }));
    }

    #[test]
    fn sub_and_superscripts_attach_to_previous_atom() {
        let n = parse("x_i^2").unwrap();
        match &row(&n)[0] {
            Node::Scripts { sub: Some(_), sup: Some(_), .. } => {}
            other => panic!("{other:?}"),
        }
        // indice composé entre accolades
        assert!(matches!(&row(&parse("M_{f3}").unwrap())[0], Node::Scripts { sub: Some(_), sup: None, .. }));
    }

    #[test]
    fn prime_is_kept_as_a_symbol() {
        let n = parse("v''").unwrap();
        assert_eq!(row(&n).len(), 3);
    }

    #[test]
    fn pmatrix_gives_rows_and_columns_with_parentheses() {
        let n = parse("\\begin{pmatrix}1&-1\\\\-1&1\\end{pmatrix}").unwrap();
        match &row(&n)[0] {
            Node::Array { rows, left, right, align_left } => {
                assert_eq!(rows.len(), 2);
                assert!(rows.iter().all(|r| r.len() == 2));
                assert_eq!((*left, *right, *align_left), (Delim::LParen, Delim::RParen, false));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn cases_are_left_aligned_with_a_brace() {
        let n = parse("\\begin{cases} a & (1)\\\\ b & (2) \\end{cases}").unwrap();
        assert!(matches!(&row(&n)[0], Node::Array { left: Delim::LBrace, right: Delim::None, align_left: true, .. }));
    }

    #[test]
    fn left_right_make_fenced_group_that_takes_scripts() {
        let n = parse("\\left(\\frac{M}{M_{cr}}\\right)^2").unwrap();
        match &row(&n)[0] {
            Node::Scripts { base, sup: Some(_), .. } => assert!(matches!(**base, Node::Fenced { left: Delim::LParen, right: Delim::RParen, .. })),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn text_keeps_spaces_and_is_roman() {
        let n = parse("\\text{selon } y").unwrap();
        assert_eq!(row(&n)[0], Node::Sym { text: "selon ".into(), font: Font::Roman, class: Class::Ord });
    }

    #[test]
    fn decimal_comma_group_is_ordinary() {
        let n = parse("20{,}19").unwrap();
        let has_punct = row(&n).iter().any(|x| matches!(x, Node::Sym { class: Class::Punct, .. }));
        assert!(!has_punct, "{n:?}");
    }

    #[test]
    fn integral_and_min_are_operators() {
        assert!(matches!(&row(&parse("\\int_0^L").unwrap())[0], Node::Scripts { base, .. } if matches!(**base, Node::Op { limits_below: false, .. })));
        assert!(matches!(&row(&parse("\\min_{v}").unwrap())[0], Node::Scripts { base, .. } if matches!(**base, Node::Op { limits_below: true, .. })));
    }

    #[test]
    fn escaped_special_characters_are_symbols() {
        let n = parse("21{,}6\\ \\% \\&").unwrap();
        let t: String = row(&n)
            .iter()
            .filter_map(|x| match x {
                Node::Sym { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(t, "21,6%&");
    }

    #[test]
    fn unknown_command_is_reported_by_name() {
        assert_eq!(parse("\\foo{x}"), Err(ParseError::Unknown("foo".into())));
    }

    #[test]
    fn unbalanced_braces_are_a_syntax_error() {
        assert!(matches!(parse("\\frac{a}{b"), Err(ParseError::Syntax(_))));
    }


    #[test]
    fn row_separator_with_vertical_space_is_accepted() {
        let n = parse("\\begin{pmatrix}a&b\\\\[2pt]c&d\\end{pmatrix}").unwrap();
        match &row(&n)[0] {
            Node::Array { rows, .. } => {
                assert_eq!(rows.len(), 2);
                // « [2pt] » ne doit pas apparaître comme texte dans une cellule
                assert!(!format!("{rows:?}").contains("text: \"[\""), "{rows:?}");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn sign_after_opening_parenthesis_is_unary() {
        let tight = layout(&parse("(+a)").unwrap(), S, &Fake).w;
        assert!((tight - 4.0 * 0.55 * S).abs() < 1e-3, "{tight}");
    }

    #[test]
    fn wide_formula_is_split_at_large_spaces() {
        let n = parse("abcd \\qquad efgh \\qquad ijkl").unwrap();
        let one = layout_lines(&n, S, 1000.0, &Fake);
        assert_eq!(one.len(), 1);
        let lines = layout_lines(&n, S, 5.0 * 0.55 * S, &Fake);
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|l| l.w <= 5.0 * 0.55 * S));
    }

    #[test]
    fn formula_without_large_space_stays_on_one_line() {
        let n = parse("a + b + c + d").unwrap();
        assert_eq!(layout_lines(&n, S, 1.0, &Fake).len(), 1);
    }

    // ---------------- mise en page

    const S: f32 = 20.0;

    #[test]
    fn row_width_is_sum_of_symbols() {
        let b = layout(&parse("ab").unwrap(), S, &Fake);
        assert!((b.w - 2.0 * 0.55 * S).abs() < 1e-3, "{}", b.w);
    }

    #[test]
    fn relation_gets_space_on_both_sides() {
        let tight = layout(&parse("ab").unwrap(), S, &Fake).w;
        let rel = layout(&parse("a=b").unwrap(), S, &Fake).w;
        assert!(rel > tight + 0.55 * S + 0.4 * S, "{rel} vs {tight}");
    }

    #[test]
    fn fraction_is_taller_than_a_letter_and_as_wide_as_its_widest_part() {
        let x = layout(&parse("x").unwrap(), S, &Fake);
        let f = layout(&parse("\\frac{abc}{d}").unwrap(), S, &Fake);
        assert!(f.asc > x.asc && f.desc > x.desc);
        assert!(f.w >= 3.0 * 0.55 * S);
        assert!(f.prims.iter().any(|p| matches!(p, Prim::Line { .. })), "trait de fraction");
    }

    #[test]
    fn superscript_raises_and_shrinks() {
        let x = layout(&parse("x").unwrap(), S, &Fake);
        let x2 = layout(&parse("x^2").unwrap(), S, &Fake);
        assert!(x2.asc > x.asc);
        let size2 = x2.prims.iter().find_map(|p| match p {
            Prim::Text { text, size, .. } if text == "2" => Some(*size),
            _ => None,
        });
        assert!(size2.unwrap() < S);
    }

    #[test]
    fn subscript_goes_below_baseline() {
        let b = layout(&parse("x_i").unwrap(), S, &Fake);
        let yi = b.prims.iter().find_map(|p| match p {
            Prim::Text { text, y, .. } if text == "i" => Some(*y),
            _ => None,
        });
        assert!(yi.unwrap() > 0.0);
    }

    #[test]
    fn matrix_delimiters_span_all_rows() {
        let one = layout(&parse("\\begin{pmatrix}1\\end{pmatrix}").unwrap(), S, &Fake);
        let four = layout(&parse("\\begin{pmatrix}1\\\\2\\\\3\\\\4\\end{pmatrix}").unwrap(), S, &Fake);
        assert!(four.asc + four.desc > 3.0 * (one.asc + one.desc));
    }

    #[test]
    fn left_right_delimiters_grow_with_content() {
        let small = layout(&parse("\\left(x\\right)").unwrap(), S, &Fake);
        let big = layout(&parse("\\left(\\frac{a}{b}\\right)").unwrap(), S, &Fake);
        assert!(big.asc + big.desc > small.asc + small.desc);
    }

    #[test]
    fn layout_is_finite_and_positive() {
        let b = layout(&parse("\\sqrt{x} + \\boxed{\\ddot v} + \\Big[a\\Big]_0^L").unwrap(), S, &Fake);
        assert!(b.w.is_finite() && b.w > 0.0 && b.asc > 0.0 && b.desc >= 0.0);
        for p in &b.prims {
            if let Prim::Text { x, y, .. } = p {
                assert!(x.is_finite() && y.is_finite());
            }
        }
    }
}
