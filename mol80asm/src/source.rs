//! The source layer: lines, columns, comments, labels, equates and substitution strings,
//! conditional compilation and the file library (manual pp. 7-9, 15-17, 21-23).

use std::collections::HashMap;

/// What a source line is, before its statements are parsed.
#[derive(Debug, Clone, PartialEq)]
pub enum RawLine {
    /// A completely blank line (discarded, SRC-16).
    Blank,
    /// `*` or `;` in column 1 (a comment line).
    Comment,
    /// `**` (page eject, printed) or `***` (page eject, not printed).
    Eject { printed: bool },
    /// A line beginning with a period (conditional compilation, DIR-29).
    Cond(String),
    /// A line of code.
    Code(CodeLine),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CodeLine {
    pub label: Option<String>,
    /// The statement field (before the semicolon), not trimmed.
    pub stmts: String,
    /// Column (1-based) where the statement field starts.
    pub stmt_col: usize,
    pub comment: String,
    /// Messages found while splitting the line (E101, E110, E105), with their text.
    pub errors: Vec<(u16, String)>,
}

/// Split a source line into its fields (SRC-3, SRC-12, SRC-15, SRC-16).
pub fn split_line(text: &str) -> RawLine {
    let text = text.trim_end_matches(['\r', '\n']);
    if text.trim().is_empty() {
        return RawLine::Blank;
    }
    if text.starts_with("***") {
        return RawLine::Eject { printed: false };
    }
    if text.starts_with("**") {
        return RawLine::Eject { printed: true };
    }
    if text.starts_with('*') || text.starts_with(';') {
        return RawLine::Comment;
    }
    if text.starts_with('.') {
        return RawLine::Cond(text.to_string());
    }
    let mut cl = CodeLine::default();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    if chars[0] != ' ' {
        while i < chars.len() && chars[i] != ' ' && chars[i] != ';' {
            i += 1;
        }
        let label: String = chars[..i].iter().collect();
        if i < chars.len() && chars[i] == ';' {
            // a label must be followed by a blank, even before a semicolon (SRC-12)
            cl.errors.push((105, format!("E105 {} is not a valid label.", label)));
        } else if !valid_label(&label) {
            cl.errors.push((105, format!("E105 {} is not a valid label.", label)));
        }
        cl.label = Some(label);
    }
    let rest: String = chars[i..].iter().collect();
    cl.stmt_col = i + 1;
    let semis: Vec<usize> = rest.char_indices().filter(|(_, c)| *c == ';').map(|(p, _)| p).collect();
    match semis.len() {
        0 => {
            cl.errors.push((101, "E101 The original line contained no ending semicolon. A semicolon has been supplied.".into()));
            cl.stmts = rest;
        }
        1 => {
            cl.stmts = rest[..semis[0]].to_string();
            cl.comment = rest[semis[0] + 1..].to_string();
        }
        _ => {
            cl.stmts = rest[..semis[0]].to_string();
            cl.comment = rest[semis[0] + 1..semis[1]].to_string();
            let pos = rest[..semis[1]].chars().count() + i + 1;
            cl.errors.push((
                110,
                format!(
                    "E110 The line contains more than one semicolon. Any characters to the right of position {} have been ignored.",
                    pos
                ),
            ));
        }
    }
    RawLine::Code(cl)
}

/// A label begins with a letter and contains letters and digits (SRC-13).
pub fn valid_label(s: &str) -> bool {
    let mut cs = s.chars();
    matches!(cs.next(), Some(c) if c.is_ascii_alphabetic()) && cs.all(|c| c.is_ascii_alphanumeric())
}

/// Split a statement field into statement words at blanks outside parentheses and literal
/// strings (SRC-3, SRC-5). Returns an error for unbalanced parentheses (SRC-6).
pub fn split_words(field: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut quote = false;
    for c in field.chars() {
        if quote {
            cur.push(c);
            if c == '\'' {
                quote = false;
            }
            continue;
        }
        match c {
            '\'' => {
                quote = true;
                cur.push(c);
            }
            '(' => {
                depth += 1;
                cur.push(c);
            }
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return Err("unbalanced parentheses".into());
                }
                cur.push(c);
            }
            ' ' if depth == 0 => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if depth != 0 || quote {
        return Err("unbalanced parentheses".into());
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    Ok(out)
}

/// The statement structure of a line: conditional prefixes and parenthesised groups.
#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    Simple(String),
    /// `test? piece` (the text before the question mark)
    Cond(String, Box<Piece>),
    Group(Vec<Piece>),
}

/// Build the statement structure from the words of a line (XFR-1, FLW-4).
pub fn structure(words: &[String]) -> Result<Vec<Piece>, String> {
    // join a lone "?" to the word before it (blanks before the question mark)
    let mut w: Vec<String> = Vec::new();
    for x in words {
        if x == "?" {
            match w.last_mut() {
                Some(p) => p.push('?'),
                None => return Err("a question mark without a test".into()),
            }
        } else {
            w.push(x.clone());
        }
    }
    let mut i = 0;
    let mut out = Vec::new();
    while i < w.len() {
        out.push(piece(&w, &mut i)?);
    }
    Ok(out)
}

fn piece(w: &[String], i: &mut usize) -> Result<Piece, String> {
    let word = &w[*i];
    *i += 1;
    if word.ends_with('?') && !word.ends_with("<=>?") {
        let test = word[..word.len() - 1].to_string();
        if *i >= w.len() {
            return Err(format!("{}? has no statement", test));
        }
        let body = piece(w, i)?;
        return Ok(Piece::Cond(test, Box::new(body)));
    }
    if is_group(word) {
        let inner = &word[1..word.len() - 1];
        let words = split_words(inner)?;
        return Ok(Piece::Group(structure(&words)?));
    }
    Ok(Piece::Simple(word.clone()))
}

/// A word is a group if it starts with "(" and that parenthesis closes at the end.
fn is_group(word: &str) -> bool {
    if !word.starts_with('(') || !word.ends_with(')') {
        return false;
    }
    let mut depth = 0;
    let mut quote = false;
    for (k, c) in word.char_indices() {
        if quote {
            if c == '\'' {
                quote = false;
            }
            continue;
        }
        match c {
            '\'' => quote = true,
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return k == word.len() - 1;
                }
            }
            _ => {}
        }
    }
    false
}

// ---------------------------------------------------------------------------------------
// Equates and substitution strings (DIR-11 to DIR-16, SRC-10)
// ---------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Equates {
    map: HashMap<String, String>,
}

impl Default for Equates {
    fn default() -> Self {
        Self::new()
    }
}

impl Equates {
    /// The standard symbols (DIR-14, p. 18).
    pub fn new() -> Self {
        let mut map = HashMap::new();
        for (k, v) in [("CR", 13), ("LF", 10), ("EX", 33), ("LP", 40), ("RP", 41), ("SC", 59), ("ULKB", 95)] {
            map.insert(k.to_string(), v.to_string());
        }
        Equates { map }
    }
    pub fn get(&self, k: &str) -> Option<&String> {
        self.map.get(k)
    }
    pub fn define(&mut self, k: &str, v: String) {
        self.map.insert(k.to_string(), v);
    }

    /// Replace each "NAME" and "(expr)" in a statement field (outside literal strings).
    /// Returns the new text and E102 messages for undefined names (1 substituted).
    pub fn substitute(&self, field: &str) -> (String, Vec<String>) {
        let mut out = String::new();
        let mut errs = Vec::new();
        let cs: Vec<char> = field.chars().collect();
        let mut i = 0;
        let mut quote = false;
        while i < cs.len() {
            let c = cs[i];
            if quote {
                out.push(c);
                if c == '\'' {
                    quote = false;
                }
                i += 1;
                continue;
            }
            if c == '\'' {
                quote = true;
                out.push(c);
                i += 1;
                continue;
            }
            if c == '"' {
                if let Some(end) = cs[i + 1..].iter().position(|&d| d == '"') {
                    let name: String = cs[i + 1..i + 1 + end].iter().collect();
                    i += end + 2;
                    out.push_str(&self.value_of(&name, &mut errs));
                    continue;
                }
            }
            out.push(c);
            i += 1;
        }
        (out, errs)
    }

    fn value_of(&self, name: &str, errs: &mut Vec<String>) -> String {
        if name.starts_with('(') && name.ends_with(')') {
            // evaluated expression: names inside are equated symbols without quotes
            match self.eval(name) {
                Ok(v) => return v.to_string(),
                Err(e) => {
                    errs.push(format!("E102 The substitution string \"{}\" is null ({}). The literal 1 has been substituted.", name, e));
                    return "1".into();
                }
            }
        }
        match self.map.get(name) {
            Some(v) => v.clone(),
            None => {
                errs.push(format!("E102 The substitution string \"{}\" is null. The literal 1 has been substituted.", name));
                "1".into()
            }
        }
    }

    /// Evaluate an integer expression whose names are equated symbols (DIR-12, p. 16).
    pub fn eval(&self, text: &str) -> Result<i64, String> {
        // replace names by their values, then use the statement parser's integer grammar
        let mut s = String::new();
        let cs: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < cs.len() {
            let c = cs[i];
            if c == '\'' {
                let st = i;
                i += 1;
                while i < cs.len() && cs[i] != '\'' {
                    i += 1;
                }
                i += 1;
                s.extend(&cs[st..i.min(cs.len())]);
                continue;
            }
            if c.is_ascii_alphabetic() {
                let st = i;
                while i < cs.len() && (cs[i].is_ascii_alphanumeric() || cs[i] == '#' || cs[i] == '$') {
                    i += 1;
                }
                let w: String = cs[st..i].iter().collect();
                if i + 1 < cs.len() && cs[i] == '.' && (cs[i + 1] == 'H' || cs[i + 1] == 'B') {
                    s.push_str(&w);
                    continue;
                }
                // an undefined name has the value zero (p. 17)
                let v = self.map.get(&w).cloned().unwrap_or_else(|| "0".into());
                s.push('(');
                s.push_str(&v);
                s.push(')');
                continue;
            }
            s.push(c);
            i += 1;
        }
        let toks = crate::syntax::tokenize(&s)?;
        let mut p = crate::syntax::Parser::new(&toks);
        let v = p.int_expr()?;
        if !p.at_end() {
            return Err(format!("{} is not an integer expression", text));
        }
        Ok(v)
    }

    /// The substitution text of an equate's right-hand side (already substituted): a single
    /// integer constant becomes its decimal value, a string its character codes (p. 16);
    /// anything else is kept as text (a parameterless macro, DIR-16).
    pub fn normalize_value(v: &str) -> String {
        let t = v.trim();
        if let Ok(toks) = crate::syntax::tokenize(t) {
            use crate::syntax::Tok;
            match toks.as_slice() {
                [Tok::Num(n)] => return n.to_string(),
                [Tok::Op("-"), Tok::Num(n)] => return (-n).to_string(),
                [Tok::Str(s)] if !s.is_empty() => {
                    let v: Vec<String> = s.iter().map(|b| b.to_string()).collect();
                    return v.join(",");
                }
                _ => {}
            }
        }
        t.to_string()
    }
}

/// If a statement field is an equate statement `symbol==value`, return its parts.
pub fn equate(field: &str) -> Option<(String, String)> {
    let t = field.trim();
    let p = t.find("==")?;
    let sym = &t[..p];
    if sym.is_empty() || sym.contains(' ') || sym.starts_with('\'') {
        return None;
    }
    Some((sym.to_string(), t[p + 2..].to_string()))
}

// ---------------------------------------------------------------------------------------
// Conditional compilation (DIR-29)
// ---------------------------------------------------------------------------------------

/// Evaluate a condition line such as `.[ARABIC]*[6000]` with the given settings.
pub fn eval_condition(line: &str, conds: &HashMap<String, i64>) -> Result<i64, String> {
    let body = line.trim_end()[1..].to_string();
    let mut s = String::new();
    let cs: Vec<char> = body.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '[' {
            let end = cs[i..].iter().position(|&c| c == ']').ok_or("missing ]")? + i;
            let name: String = cs[i + 1..end].iter().collect();
            let v = conds.get(&name).copied().unwrap_or(0);
            s.push_str(&format!("({})", v));
            i = end + 1;
            continue;
        }
        s.push(cs[i]);
        i += 1;
    }
    let toks = crate::syntax::tokenize(&s)?;
    let mut p = crate::syntax::Parser::new(&toks);
    let v = p.int_expr()?;
    if !p.at_end() {
        return Err(format!("{} is not a valid condition", line));
    }
    Ok(v)
}

/// The default conditions of the compilation templates (p. 21).
pub fn default_conditions() -> HashMap<String, i64> {
    let mut m = HashMap::new();
    m.insert("8000".to_string(), 1);
    m.insert("ARABIC".to_string(), 0);
    m.insert("6000".to_string(), 0);
    m
}

// ---------------------------------------------------------------------------------------
// The file library (DIR-28)
// ---------------------------------------------------------------------------------------

/// Files of a source library: `/FILE name.` ... `/FILE (END).`, ended by
/// `/FILE (END OF LIBRARY).`
#[derive(Debug, Clone, Default)]
pub struct Library {
    pub files: HashMap<String, Vec<String>>,
}

impl Library {
    pub fn add_text(&mut self, text: &str) -> Result<(), String> {
        let mut cur: Option<(String, Vec<String>)> = None;
        for line in text.lines() {
            let l = line.trim_end();
            if let Some(rest) = l.strip_prefix("/FILE ") {
                let name = rest.trim_end_matches('.').to_string();
                if name == "(END)" {
                    match cur.take() {
                        Some((n, v)) => {
                            self.files.insert(n, v);
                        }
                        None => return Err("/FILE (END). without a file header".into()),
                    }
                } else if name == "(END OF LIBRARY)" {
                    break;
                } else {
                    if cur.is_some() {
                        return Err(format!("/FILE {}. inside another file", name));
                    }
                    cur = Some((name, Vec::new()));
                }
                continue;
            }
            if let Some((_, v)) = cur.as_mut() {
                v.push(line.to_string());
            }
        }
        if let Some((n, _)) = cur {
            return Err(format!("file {} has no /FILE (END). marker", n));
        }
        Ok(())
    }
}
