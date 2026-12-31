//! Column-aware lexer for MOL80.
//!
//! MOL80 source has three zones per line, as on the real listing page (`mol80_0001.pdf`):
//! ```text
//! MSCRL   SCURSL:A:B 0:A 1:C;           Move the cursor to position one
//! label   statements, blank-separated;  comment (after the first `;`)
//! ```
//! A label is the word starting in column 1; it does NOT end with a colon, which leaves `:`
//! unambiguous as the assign operator. A line without `;` has no comment field (unless it
//! reaches `COMMENT_COL`). A line whose first non-blank character is `*` is a comment.
//!
//! Several lexical details are still unverified against the official manual; each is isolated
//! behind a single constant/function so a confirmed value is a one-line change:
//!   * `COMMENT_COL`  — where the inline comment field begins. [VERIFY ~40]
//!   * `parse_number` — radix markers for hex/binary/decimal. [VERIFY]
//!   * `NAME EQU expr` — named absolute constants (our-convention placeholder). [VERIFY]
//!     The name is in the label field; `expr` is numbers/earlier equates joined by `+`/`-`.
//!     Resolved here in a pre-pass: uses become numeric tokens, including inside `PORT(...)`.

use crate::diag::Diagnostics;
use crate::token::{FlagKind, Reg, Span, Token, TokenKind};
use std::collections::HashMap;

/// Column (1-based) at which a column-based inline comment field begins — everything from here
/// to end of line would be treated as a comment with no delimiter.
///
/// The real MOL80 inline-comment column is [VERIFY] (user recalls ~40). Hard-truncating at a
/// guessed column breaks legitimate long lines (e.g. a `DB` with a long string), so for now we
/// set this past any reasonable line length (effectively disabled) and rely on full-line `*`
/// comments for hand-written source. When the manual confirms the real column, set it here.
pub const COMMENT_COL: usize = 1_000;

pub struct Lexer<'a> {
    diags: &'a mut Diagnostics,
    /// Named constants from `NAME EQU value` lines, collected in a pre-pass so a constant can be
    /// used anywhere in the file (before or after its definition). Uses are replaced by their
    /// value as numeric tokens, so they behave exactly like literals (absolute, never
    /// relocated). EQU syntax is our-convention [VERIFY]; see the module notes.
    /// `(value, is_var)`: `NAME EQU v` is a constant (immediate); `NAME VAR a` names a memory
    /// address, so `NAME:A` / `A:NAME` / `NAME:HL` / `HL:NAME` are direct loads/stores.
    equates: HashMap<String, (i64, bool)>,
}

impl<'a> Lexer<'a> {
    pub fn new(diags: &'a mut Diagnostics) -> Self {
        Lexer { diags, equates: HashMap::new() }
    }

    /// Tokenize an entire source string into a flat token stream (lines separated by `Eol`,
    /// terminated by `Eof`).
    pub fn tokenize(&mut self, src: &str) -> Vec<Token> {
        // Pre-pass: gather every `NAME EQU value` so uses can appear before the definition.
        self.collect_equates(src);
        self.tokenize_collected(src)
    }

    /// Collect the equates of `src` (for assembling several files that share equates).
    pub fn collect(&mut self, src: &str) {
        self.collect_equates(src);
    }

    /// The equates collected so far.
    pub fn equates(&self) -> &HashMap<String, (i64, bool)> {
        &self.equates
    }

    /// Use equates collected elsewhere (e.g. from every file of a multi-file assembly).
    pub fn with_equates(mut self, equates: HashMap<String, (i64, bool)>) -> Self {
        self.equates = equates;
        self
    }

    /// Tokenize without collecting equates first (they were provided by `with_equates`).
    pub fn tokenize_collected(&mut self, src: &str) -> Vec<Token> {
        let mut tokens = Vec::new();
        for (idx, raw_line) in src.lines().enumerate() {
            let line_no = (idx + 1) as u32;
            self.tokenize_line(raw_line, line_no, &mut tokens);
            tokens.push(Token::new(
                TokenKind::Eol,
                Span::new(line_no, (raw_line.chars().count() + 1) as u32, 0),
            ));
        }
        let last_line = src.lines().count().max(1) as u32;
        tokens.push(Token::new(TokenKind::Eof, Span::new(last_line, 1, 0)));
        tokens
    }

    fn tokenize_line(&mut self, line: &str, line_no: u32, out: &mut Vec<Token>) {
        // Work in chars so column numbers are character-based.
        let chars: Vec<char> = line.chars().collect();

        // Full-line comment: if the first non-blank character is '*', ignore the whole line.
        // (Our-convention placeholder for writing .mol files by hand; the confirmed MOL80
        // comment model is column-based. [VERIFY] the real full-line/block comment form.)
        if let Some(first) = chars.iter().find(|c| !c.is_whitespace()) {
            if *first == '*' {
                return;
            }
        }
        if is_comment_continuation(&chars) {
            return;
        }

        // `NAME EQU value` defines a constant (handled entirely in the pre-pass). It produces no
        // tokens: it is not an address label and emits no bytes.
        if split_equ_line(&chars).is_some() {
            return;
        }

        // The statements end at the first `;` outside quotes: the rest of the line is the
        // comment, as on the real listings (`A:SAMT(H*)<L>;   Save the move amount.`).
        let stmt_end = statement_end(&chars).min(COMMENT_COL - 1);

        // `NAME==value;` is a MOL80 equate (also handled in the pre-pass).
        if split_double_equ(&chars[..stmt_end]).is_some() {
            return;
        }

        // --- Zone 1: the label, a word starting in column 1 and ended by a blank ---
        let mut label_end = 0;
        if !chars.is_empty() && !chars[0].is_whitespace() {
            while label_end < stmt_end && !chars[label_end].is_whitespace() {
                label_end += 1;
            }
            let label: String = chars[..label_end].iter().collect();
            if !label.is_empty() {
                if self.equates.contains_key(&label) {
                    self.diags.push(crate::diag::Diagnostic::error(
                        format!("label '{}' conflicts with an EQU of the same name", label),
                        Span::new(line_no, 1, label.chars().count() as u32),
                    ));
                }
                out.push(Token::new(
                    TokenKind::Label(label.clone()),
                    Span::new(line_no, 1, label.chars().count() as u32),
                ));
            }
        }

        // --- Zone 2: the statements, after the label, up to `;` (or the comment column) ---
        let instr_end = stmt_end.min(chars.len());
        let instr_start = label_end.min(instr_end);
        self.tokenize_instruction(&chars, instr_start, instr_end, line_no, out);
    }

    fn tokenize_instruction(
        &mut self,
        chars: &[char],
        start: usize,
        end: usize,
        line_no: u32,
        out: &mut Vec<Token>,
    ) {
        let mut i = start;
        while i < end {
            let c = chars[i];
            let col = (i + 1) as u32;

            if c.is_whitespace() {
                i += 1;
                continue;
            }

            // Double-quoted string literal (for DB). Runs to the closing quote (no escapes).
            if c == '"' {
                let mut j = i + 1;
                while j < end && chars[j] != '"' {
                    j += 1;
                }
                let s: String = chars[i + 1..j.min(end)].iter().collect();
                if j < end && chars[j] == '"' {
                    // `"NAME"` is a reference to a `NAME==value` equate (as in `"WAIT":A`);
                    // any other double-quoted text is a string for DB.
                    let kind = match self.equates.get(&s) {
                        Some(&(v, false)) => TokenKind::Num(v),
                        Some(&(v, true)) => TokenKind::Var(v),
                        None => TokenKind::Str(s),
                    };
                    out.push(Token::new(kind, Span::new(line_no, col, (j - i + 1) as u32)));
                    i = j + 1;
                } else {
                    self.diags.push(crate::diag::Diagnostic::error(
                        "unterminated string literal",
                        Span::new(line_no, col, (end - i) as u32),
                    ));
                    i = end;
                }
                continue;
            }

            // Single-quoted literal: an external name (`CALL('MTALERT')`) or a character
            // constant. A doubled quote inside stands for one quote ('string''s').
            if c == '\'' {
                let mut s = String::new();
                let mut j = i + 1;
                let mut closed = false;
                while j < end {
                    if chars[j] == '\'' {
                        if j + 1 < end && chars[j + 1] == '\'' {
                            s.push('\'');
                            j += 2;
                            continue;
                        }
                        closed = true;
                        break;
                    }
                    s.push(chars[j]);
                    j += 1;
                }
                if closed {
                    out.push(Token::new(TokenKind::Ext(s), Span::new(line_no, col, (j - i + 1) as u32)));
                    i = j + 1;
                } else {
                    self.diags.push(crate::diag::Diagnostic::error(
                        "unterminated quoted name",
                        Span::new(line_no, col, (end - i) as u32),
                    ));
                    i = end;
                }
                continue;
            }

            // Multi-char operators, matched longest-first.
            if let Some((kind, width)) = self.match_operator(chars, i, end) {
                out.push(Token::new(kind, Span::new(line_no, col, width as u32)));
                i += width;
                continue;
            }

            // Numeric literal.
            if c.is_ascii_digit() {
                let (value, width) = self.lex_number(chars, i, end, line_no);
                out.push(Token::new(TokenKind::Num(value), Span::new(line_no, col, width as u32)));
                i += width;
                continue;
            }

            // Identifier / register / flag keyword.
            if is_ident_start(c) {
                let mut j = i;
                while j < end && is_ident_part(chars[j]) {
                    j += 1;
                }
                let word: String = chars[i..j].iter().collect();

                // Special form: PORT(n) — an I/O port operand. If `PORT` is immediately
                // followed by `(`, consume `(n)` and emit a single Port token.
                if word.eq_ignore_ascii_case("PORT") && j < end && chars[j] == '(' {
                    if let Some((port, consumed)) = self.lex_port_tail(chars, j, end, line_no) {
                        out.push(Token::new(
                            TokenKind::Port(port),
                            Span::new(line_no, col, (j - i + consumed) as u32),
                        ));
                        i = j + consumed;
                        continue;
                    }
                }

                // A bare identifier that names an EQU constant becomes its numeric value.
                let kind = match classify_word(&word) {
                    TokenKind::Ident(name) if is_reserved_word(&name) => TokenKind::Ident(name),
                    TokenKind::Ident(name) => match self.equates.get(&name) {
                        Some(&(v, false)) => TokenKind::Num(v),
                        Some(&(v, true)) => TokenKind::Var(v),
                        None => TokenKind::Ident(name),
                    },
                    other => other,
                };
                out.push(Token::new(kind, Span::new(line_no, col, (j - i) as u32)));
                i = j;
                continue;
            }

            // `(HL)` / `(STK)` are handled as word-like below, but a bare `(` is an operator.
            // Anything we reach here is unexpected.
            self.diags
                .push(crate::diag::Diagnostic::error(
                    format!("unexpected character '{}'", c),
                    Span::new(line_no, col, 1),
                )
                .with_snippet(c.to_string()));
            i += 1;
        }
    }

    /// Try to match an operator token at position `i`. Longest-match first so `+*`/`-*`/`**`
    /// beat `+`/`-`/`*`.
    fn match_operator(&self, chars: &[char], i: usize, end: usize) -> Option<(TokenKind, usize)> {
        let c = chars[i];
        let next = if i + 1 < end { Some(chars[i + 1]) } else { None };

        match (c, next) {
            ('+', Some('*')) => Some((TokenKind::PlusStar, 2)),
            ('-', Some('*')) => Some((TokenKind::MinusStar, 2)),
            ('*', Some('*')) => Some((TokenKind::StarStar, 2)),
            ('+', _) => Some((TokenKind::Plus, 1)),
            ('-', _) => Some((TokenKind::Minus, 1)),
            ('*', _) => Some((TokenKind::Star, 1)),
            (':', _) => Some((TokenKind::Colon, 1)),
            ('/', Some('=')) => Some((TokenKind::NotEqual, 2)),
            ('/', _) => Some((TokenKind::Slash, 1)),
            ('?', _) => Some((TokenKind::Question, 1)),
            ('=', _) => Some((TokenKind::Equal, 1)),
            ('>', Some('=')) => Some((TokenKind::GtEq, 2)),
            ('>', _) => Some((TokenKind::Gt, 1)),
            ('<', _) => Some((TokenKind::Lt, 1)),
            (',', _) => Some((TokenKind::Comma, 1)),
            // `(HL)` / `(STK)` / `(BC)` / `(DE)` are lexed as a parenthesized register group.
            ('(', _) => {
                // Look ahead for a `)`; if the inside is a known mem/stack keyword, emit a Reg.
                let mut j = i + 1;
                while j < end && chars[j] != ')' {
                    j += 1;
                }
                if j < end && chars[j] == ')' {
                    let inside: String = chars[i + 1..j].iter().collect::<String>();
                    if let Some(reg) = parenthesized_reg(&inside) {
                        return Some((TokenKind::Reg(reg), (j - i + 1)));
                    }
                    // A `(` right after a word opens that keyword's argument list
                    // (`CALL(X)`, `NOT(A)`, `BYTE(1,2)`), so it is never a memory operand.
                    let after_word = i > 0 && is_ident_part(chars[i - 1]);
                    if !after_word {
                        if let Some(kind) = self.memory_operand(inside.trim()) {
                            return Some((kind, j - i + 1));
                        }
                    }
                }
                Some((TokenKind::LParen, 1))
            }
            (')', _) => Some((TokenKind::RParen, 1)),
            _ => None,
        }
    }

    /// The memory operands written in parentheses (other than `(HL)`, `(BC)`, `(DE)`, `(STK)`):
    ///   * `(HL+n)` — n bytes past HL, a field of a work block. [HYPOTHESIS for the encoding]
    ///   * `(NAME)` — the memory at a label (an `AtSym`), or at an equate's value (a `Var`).
    ///   * `(n)` — the memory at address n (a `Var`).
    fn memory_operand(&self, inside: &str) -> Option<TokenKind> {
        let upper = inside.to_ascii_uppercase();
        if let Some(off) = upper.strip_prefix("HL+") {
            return parse_number(off).map(TokenKind::Field);
        }
        let first = inside.chars().next()?;
        if first.is_ascii_digit() {
            return parse_number(inside).map(TokenKind::Var);
        }
        if is_ident_start(first) && inside.chars().all(is_ident_part) {
            if !matches!(classify_word(inside), TokenKind::Ident(_)) {
                return None;
            }
            return Some(match self.equates.get(inside) {
                Some(&(v, _)) => TokenKind::Var(v),
                None => TokenKind::AtSym(inside.to_string()),
            });
        }
        None
    }

    /// Lex the `(n)` tail of a `PORT(n)` operand, with `lp` at the `(`. Returns the port number
    /// (0..=255) and the number of chars consumed (the `(`, the digits, and the `)`), or None if
    /// the form is malformed (caller then falls back to treating `PORT` as an identifier).
    fn lex_port_tail(
        &mut self,
        chars: &[char],
        lp: usize,
        end: usize,
        line_no: u32,
    ) -> Option<(u8, usize)> {
        // Find the matching ')'.
        let mut j = lp + 1;
        while j < end && chars[j] != ')' {
            j += 1;
        }
        if j >= end || chars[j] != ')' {
            return None; // no closing paren
        }
        let inside: String = chars[lp + 1..j].iter().collect::<String>();
        let inside = inside.trim();
        let consumed = j - lp + 1; // '(' .. ')'
        let span = Span::new(line_no, (lp + 1) as u32, inside.chars().count() as u32);
        match self.eval_expr(inside) {
            Ok(value) if (0..=255).contains(&value) => Some((value as u8, consumed)),
            Ok(value) => {
                self.diags.push(crate::diag::Diagnostic::error(
                    format!("port number {} out of range (0..=255)", value),
                    span,
                ));
                Some((0, consumed))
            }
            Err(msg) => {
                self.diags.push(crate::diag::Diagnostic::error(
                    format!("invalid port '{}': {}", inside, msg),
                    span,
                ));
                Some((0, consumed))
            }
        }
    }

    /// Pre-pass: collect every `NAME EQU expr` line into `self.equates`, in source order (an
    /// equate may only reference earlier equates).
    fn collect_equates(&mut self, src: &str) {
        for (idx, raw_line) in src.lines().enumerate() {
            let line_no = (idx + 1) as u32;
            let chars: Vec<char> = raw_line.chars().collect();
            match chars.iter().find(|c| !c.is_whitespace()) {
                None => continue,
                Some('*') => continue,
                _ => {}
            }
            if is_comment_continuation(&chars) {
                continue;
            }
            let stmt_end = statement_end(&chars);
            let equ = match split_equ_line(&chars) {
                Some(e) => e,
                None => match split_double_equ(&chars[..stmt_end]) {
                    Some(e) => e,
                    None => continue,
                },
            };
            let span = Span::new(line_no, 1, chars.len().max(1) as u32);
            let Some(name) = equ.name else {
                self.diags.push(crate::diag::Diagnostic::error("EQU requires a name in the label field", span));
                continue;
            };
            // A `NAME==value` equate is used in quotes ("WAIT"), so it may reuse a keyword's
            // name, as the real listing does with "WAIT"; a bare keyword is still a keyword.
            let quoted_only = equ.quoted_only && is_ident_name(&name);
            if !quoted_only && !is_valid_equ_name(&name) {
                self.diags.push(crate::diag::Diagnostic::error(
                    format!("'{}' is not a valid or is a reserved name for EQU", name),
                    span,
                ));
                continue;
            }
            if self.equates.contains_key(&name) {
                self.diags.push(crate::diag::Diagnostic::error(
                    format!("duplicate EQU '{}'", name),
                    span,
                ));
                continue;
            }
            match self.eval_expr(&equ.expr) {
                Ok(v) => {
                    self.equates.insert(name, (v, equ.is_var));
                }
                Err(msg) => self.diags.push(crate::diag::Diagnostic::error(
                    format!("invalid EQU value for '{}': {}", name, msg),
                    span,
                )),
            }
        }
    }

    /// Evaluate `term (+|- term)*` where a term is a number or an earlier equate.
    fn eval_expr(&self, text: &str) -> Result<i64, String> {
        let mut total: i64 = 0;
        let mut sign: i64 = 1;
        let mut term = String::new();
        let flush = |term: &mut String, sign: i64, total: &mut i64, this: &Self| -> Result<(), String> {
            let v = this.eval_term(term.trim())?;
            *total = total
                .checked_add(sign.checked_mul(v).ok_or("arithmetic overflow")?)
                .ok_or("arithmetic overflow")?;
            term.clear();
            Ok(())
        };
        for ch in text.chars() {
            if ch == '+' || ch == '-' {
                flush(&mut term, sign, &mut total, self)?;
                sign = if ch == '+' { 1 } else { -1 };
            } else {
                term.push(ch);
            }
        }
        flush(&mut term, sign, &mut total, self)?;
        Ok(total)
    }

    fn eval_term(&self, t: &str) -> Result<i64, String> {
        // `"NAME"`: a reference to an earlier equate; `'c'`: a character constant.
        if let Some(name) = t.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            return self.eval_term(name);
        }
        if let Some(c) = t.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
            let mut it = c.chars();
            return match (it.next(), it.next()) {
                (Some(ch), None) => Ok(ch as i64),
                _ => Err(format!("only one-character constants are supported: '{}'", c)),
            };
        }
        let first = t.chars().next().ok_or_else(|| "missing operand".to_string())?;
        if first.is_ascii_digit() {
            parse_number(t).ok_or_else(|| format!("invalid numeric literal '{}'", t))
        } else if is_ident_start(first) && t.chars().all(is_ident_part) {
            self.equates
                .get(t)
                .map(|&(v, _)| v)
                .ok_or_else(|| format!("undefined equate '{}'", t))
        } else {
            Err(format!("invalid operand '{}'", t))
        }
    }

    /// Lex a numeric literal starting at `i`. Returns (value, width-in-chars).
    ///
    /// Radix markers are unverified; the placeholder scheme is:
    ///   * trailing `H` → hexadecimal (e.g. `3EH`)
    ///   * trailing `B` → binary (e.g. `1010B`)
    ///   * otherwise     → decimal
    /// All radix handling lives here so a confirmed scheme is a one-function change. [VERIFY]
    fn lex_number(&mut self, chars: &[char], i: usize, end: usize, line_no: u32) -> (i64, usize) {
        let mut j = i;
        while j < end && (chars[j].is_ascii_alphanumeric()) {
            j += 1;
        }
        // MOL80's radix suffixes: `16.H` (hex), `1010.B` (binary). [from the user's notes]
        if j + 1 < end
            && chars[j] == '.'
            && matches!(chars[j + 1], 'H' | 'h' | 'B' | 'b')
            && (j + 2 >= end || !is_ident_part(chars[j + 2]))
        {
            j += 2;
        }
        let text: String = chars[i..j].iter().collect();
        let width = j - i;

        let value = parse_number(&text).unwrap_or_else(|| {
            self.diags.push(
                crate::diag::Diagnostic::error(
                    format!("invalid numeric literal '{}'", text),
                    Span::new(line_no, (i + 1) as u32, width as u32),
                )
                .with_snippet(text.clone()),
            );
            0
        });
        (value, width)
    }
}

/// Parse a MOL80 numeric literal to its value. Placeholder radix scheme (see `lex_number`).
/// Isolated as a free function so tests and the lexer share one definition. [VERIFY]
pub fn parse_number(text: &str) -> Option<i64> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    let upper = t.to_ascii_uppercase();
    // MOL80 spelling: `0F72.H`, `1010.B`.
    if let Some(body) = upper.strip_suffix(".H") {
        return i64::from_str_radix(body, 16).ok();
    }
    if let Some(body) = upper.strip_suffix(".B") {
        return i64::from_str_radix(body, 2).ok();
    }
    if let Some(body) = upper.strip_suffix('H') {
        i64::from_str_radix(body, 16).ok()
    } else if let Some(body) = upper.strip_suffix('B') {
        i64::from_str_radix(body, 2).ok()
    } else {
        t.parse::<i64>().ok()
    }
}

struct EquLine {
    /// True for `NAME VAR addr` (a memory variable), false for `NAME EQU value`.
    is_var: bool,
    /// True for MOL80's `NAME==value`, which may be named like a keyword.
    quoted_only: bool,
    name: Option<String>,
    expr: String,
}

/// Recognize `NAME EQU expr`: the name sits in the label field, `EQU` starts the instruction
/// field (the next word after the label).
fn split_equ_line(chars: &[char]) -> Option<EquLine> {
    // The name is the word in column 1 (if any); `EQU`/`VAR` is the next word.
    let mut k = 0;
    while k < chars.len() && !chars[k].is_whitespace() {
        k += 1;
    }
    let rest: String = chars[k..].iter().collect();
    let rest = rest.trim_start();
    let head = rest.get(..3)?;
    let is_var = head.eq_ignore_ascii_case("VAR");
    if !is_var && !head.eq_ignore_ascii_case("EQU") {
        return None;
    }
    let tail = &rest[3..];
    if !tail.is_empty() && !tail.starts_with(char::is_whitespace) {
        return None;
    }
    let name: String = chars[..k].iter().collect::<String>();
    let name = if name.is_empty() { None } else { Some(name) };
    Some(EquLine { is_var, quoted_only: false, name, expr: tail.trim().to_string() })
}

/// The column (1-based) where the comment field starts by convention. Statements end
/// before it; a comment that doesn't fit on its statement's line continues on lines of
/// their own, starting here. [CONFIRMED by the user and the listing page]
pub const COMMENT_FIELD_COL: usize = 39;

/// A comment continued on a line of its own: nothing before column 39.
fn is_comment_continuation(chars: &[char]) -> bool {
    match chars.iter().position(|c| !c.is_whitespace()) {
        Some(i) => i >= COMMENT_FIELD_COL - 1,
        None => false,
    }
}

/// Where a line's statements end: the first `;` outside a quoted literal, or the line's end.
fn statement_end(chars: &[char]) -> usize {
    let mut quote: Option<char> = None;
    for (i, &c) in chars.iter().enumerate() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == ';' => return i,
            None => {}
        }
    }
    chars.len()
}

/// Recognize a MOL80 equate `NAME==value` (the whole statement field). The value may be a
/// number, `"NAME"`, `'c'`, or a quoted expression such as `"(4+CR)"`; only `+` and `-` are
/// supported in expressions.
fn split_double_equ(chars: &[char]) -> Option<EquLine> {
    let text: String = chars.iter().collect();
    let text = text.trim();
    let (name, value) = text.split_once("==")?;
    if name.is_empty() || name.contains(char::is_whitespace) || value.contains(char::is_whitespace) {
        return None;
    }
    let mut v = value;
    // `"(4+CR*2)"` style: a quoted, parenthesized expression.
    if v.len() >= 2 && v.starts_with('"') && v.ends_with('"') && v[1..v.len() - 1].starts_with('(') {
        v = &v[1..v.len() - 1];
    }
    if v.starts_with('(') && v.ends_with(')') {
        v = &v[1..v.len() - 1];
    }
    Some(EquLine { is_var: false, quoted_only: true, name: Some(name.to_string()), expr: v.to_string() })
}

/// An EQU name must be an identifier that is not a register, flag, or directive keyword.
fn is_valid_equ_name(name: &str) -> bool {
    let mut it = name.chars();
    match it.next() {
        Some(c) if is_ident_start(c) => {}
        _ => return false,
    }
    if !name.chars().all(is_ident_part) {
        return false;
    }
    if !matches!(classify_word(name), TokenKind::Ident(_)) {
        return false;
    }
    !is_reserved_word(name)
}

/// Words with a meaning of their own in the statement field.
fn is_reserved_word(name: &str) -> bool {
    [
        "CALL", "RTN", "ORG", "DB", "DW", "DS", "EQU", "VAR", "PORT", "PAUSE", "WAIT", "NOT", "DEC",
        "ENTRY", "BYTE", "WORD", "LOCATION", "TITLE",
    ]
    .iter()
    .any(|k| name.eq_ignore_ascii_case(k))
}

/// An identifier (letters, digits, `_` and `.`, starting with a letter, `_` or `.`).
fn is_ident_name(name: &str) -> bool {
    name.chars().next().is_some_and(is_ident_start) && name.chars().all(is_ident_part)
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '.'
}

fn is_ident_part(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '.'
}

/// Classify a bare word as a register, flag, or generic identifier.
fn classify_word(word: &str) -> TokenKind {
    match word.to_ascii_uppercase().as_str() {
        "A" => TokenKind::Reg(Reg::A),
        "B" => TokenKind::Reg(Reg::B),
        "C" => TokenKind::Reg(Reg::C),
        "D" => TokenKind::Reg(Reg::D),
        "E" => TokenKind::Reg(Reg::E),
        "H" => TokenKind::Reg(Reg::H),
        "L" => TokenKind::Reg(Reg::L),
        "HL" => TokenKind::Reg(Reg::HL),
        "BC" => TokenKind::Reg(Reg::BC),
        "DE" => TokenKind::Reg(Reg::DE),
        "SP" => TokenKind::Reg(Reg::SP),
        // `STK` (no parens) is the stack operand used for push/pop: `HL:STK`, `STK:HL`.
        "STK" => TokenKind::Reg(Reg::Stk),
        "FC" => TokenKind::Flag(FlagKind::C),
        "FP" => TokenKind::Flag(FlagKind::P),
        "FS" => TokenKind::Flag(FlagKind::S),
        "FZ" => TokenKind::Flag(FlagKind::Z),
        "FI" => TokenKind::Flag(FlagKind::I),
        _ => TokenKind::Ident(word.to_string()),
    }
}

/// Map the inside of a `(...)` group to a register operand, if recognized.
fn parenthesized_reg(inside: &str) -> Option<Reg> {
    match inside.trim().to_ascii_uppercase().as_str() {
        "HL" => Some(Reg::M),
        "STK" => Some(Reg::Stk),
        "BC" => Some(Reg::AtBC),
        "DE" => Some(Reg::AtDE),
        _ => None,
    }
}
