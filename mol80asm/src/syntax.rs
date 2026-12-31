//! Statement syntax: tokens and the parse of one MOL statement (manual pp. 24-61).
//!
//! The source layer (`source.rs`) has already removed the label and the comment, applied
//! quotation-mark substitution and split the line into statements at blanks. This module
//! turns the text of one statement into a [`Stmt`].
//!
//! Grammar used here (from the forms in the manual; "elem" is the manual's operand or
//! expression on either side of a colon):
//!
//! ```text
//! stmt   := lexp '?' stmt | '(' stmt* ')' | '/' target | verb | chain | chain '/' chain
//! chain  := elem (':' elem)*                         x:y:z = x:y y:z (XFR-9)
//! elem   := ['-'] term (op term)* ['<' reglist '>']  op = + - ** +* -* <* >* / *
//! term   := atom (',' atom)*                         comma lists (STK-8, LS-4, LOG-4)
//! ```

use std::fmt;

// ---------------------------------------------------------------------------------------
// Values that are resolved at link time
// ---------------------------------------------------------------------------------------

/// A symbol in a value: a label of this module, or an external name ('name').
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Sym {
    Label(String),
    Ext(String),
}

/// A value: a constant plus a sum of symbols with coefficients (+1 or -1 in practice).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Val {
    pub k: i64,
    pub syms: Vec<(i64, Sym)>,
}

impl Val {
    pub fn num(k: i64) -> Val {
        Val { k, syms: Vec::new() }
    }
    pub fn label(name: &str) -> Val {
        Val { k: 0, syms: vec![(1, Sym::Label(name.to_string()))] }
    }
    pub fn ext(name: &str) -> Val {
        Val { k: 0, syms: vec![(1, Sym::Ext(name.to_string()))] }
    }
    /// The value as a plain number, if it has no symbols.
    pub fn as_num(&self) -> Option<i64> {
        if self.syms.is_empty() {
            Some(self.k)
        } else {
            None
        }
    }
    pub fn plus(mut self, other: &Val) -> Val {
        self.k += other.k;
        for s in &other.syms {
            self.syms.push(s.clone());
        }
        self.normalize();
        self
    }
    pub fn neg(mut self) -> Val {
        self.k = -self.k;
        for s in &mut self.syms {
            s.0 = -s.0;
        }
        self
    }
    pub fn minus(self, other: &Val) -> Val {
        self.plus(&other.clone().neg())
    }
    pub fn add_k(mut self, k: i64) -> Val {
        self.k += k;
        self
    }
    fn normalize(&mut self) {
        let mut out: Vec<(i64, Sym)> = Vec::new();
        for (c, s) in self.syms.drain(..) {
            if let Some(e) = out.iter_mut().find(|e| e.1 == s) {
                e.0 += c;
            } else {
                out.push((c, s));
            }
        }
        out.retain(|e| e.0 != 0);
        self.syms = out;
    }
}

impl fmt::Display for Val {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Written back in MOL syntax as far as possible: label, label(k), label1-label2, n.
        let mut first = true;
        for (c, s) in &self.syms {
            if *c < 0 {
                write!(f, "-")?;
            } else if !first {
                write!(f, "+")?;
            }
            first = false;
            match s {
                Sym::Label(n) => write!(f, "{}", n)?,
                Sym::Ext(n) => write!(f, "'{}'", n)?,
            }
            if c.abs() != 1 {
                write!(f, "*{}", c.abs())?;
            }
        }
        if first {
            write!(f, "{}", self.k)
        } else if self.k != 0 {
            write!(f, "({})", self.k)
        } else {
            Ok(())
        }
    }
}

// ---------------------------------------------------------------------------------------
// Tokens
// ---------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Name(String),
    Num(i64),
    /// 'string' (after '' unescaping), as /CHAR values.
    Str(Vec<u8>),
    /// Operators and punctuation, e.g. ":", "**", "<=>", "(", "°".
    Op(&'static str),
}

const OPS: &[&str] = &[
    "<=>", "**", "+*", "-*", "<*", ">*", "/=", "<=", ">=", "==", "=", "+", "-", "*", "/", "<",
    ">", ":", ",", "?", "(", ")", "°",
];

/// Split a statement into tokens. Errors are returned as the manual's message text.
pub fn tokenize(s: &str) -> Result<Vec<Tok>, String> {
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < cs.len() {
        let c = cs[i];
        if c == ' ' {
            i += 1;
            continue;
        }
        if c == '\'' {
            let mut bytes = Vec::new();
            i += 1;
            loop {
                if i >= cs.len() {
                    return Err("unterminated literal string".into());
                }
                if cs[i] == '\'' {
                    if i + 1 < cs.len() && cs[i + 1] == '\'' {
                        bytes.push(b'\'');
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                match crate::chars::char_value(cs[i]) {
                    Some(v) => bytes.push(v),
                    None => return Err(format!("E103 Character '{}' is not valid.", cs[i])),
                }
                i += 1;
            }
            out.push(Tok::Str(bytes));
            continue;
        }
        if c.is_ascii_alphanumeric() || c == '#' || c == '$' {
            let st = i;
            while i < cs.len() && (cs[i].is_ascii_alphanumeric() || cs[i] == '#' || cs[i] == '$') {
                i += 1;
            }
            let word: String = cs[st..i].iter().collect();
            // n.H and n.B (DIR-13)
            if i + 1 < cs.len() && cs[i] == '.' && (cs[i + 1] == 'H' || cs[i + 1] == 'B') {
                let radix = if cs[i + 1] == 'H' { 16 } else { 2 };
                let after = i + 2;
                let ok_end = after >= cs.len() || !cs[after].is_ascii_alphanumeric();
                if ok_end {
                    match i64::from_str_radix(&word, radix) {
                        Ok(v) => {
                            out.push(Tok::Num(v));
                            i = after;
                            continue;
                        }
                        Err(_) => return Err(format!("{}.{} is not a valid number", word, cs[i + 1])),
                    }
                }
            }
            if word.chars().next().unwrap().is_ascii_digit() {
                match word.parse::<i64>() {
                    Ok(v) => out.push(Tok::Num(v)),
                    Err(_) => return Err(format!("{} is not a valid number", word)),
                }
            } else {
                out.push(Tok::Name(word));
            }
            continue;
        }
        let rest: String = cs[i..].iter().take(3).collect();
        let mut matched = None;
        for op in OPS {
            if rest.starts_with(op) {
                matched = Some(*op);
                break;
            }
        }
        match matched {
            Some(op) => {
                out.push(Tok::Op(op));
                i += op.chars().count();
            }
            None => return Err(format!("E103 Character '{}' is not valid.", c)),
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------
// Statement AST
// ---------------------------------------------------------------------------------------

/// Base of an indexed operand: `offset(HL)` or `offset(H*)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    HL,
    HStar,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Atom {
    /// A, B, C, D, E, H, L.
    R(char),
    /// BC, DE, HL (written as their first letter: 'B', 'D', 'H').
    Pair(char),
    SP,
    STK,
    /// (HL)
    M,
    /// (BC), (DE)
    Ind(char),
    /// (STK) (only in `/(STK)`)
    IndStk,
    /// (HL+A): the archaic indexed operand (IX-9, IX-10)
    IndHLA,
    /// A flag register used as an operand: FC, FZ, FS, FP, FI ("FC", ...).
    Flag(&'static str),
    /// Work-register `F` in `<F>`.
    F,
    Num(i64),
    /// A literal string of two or more characters (a single one is a Num).
    Str(Vec<u8>),
    /// A label as a memory operand: `label` or `label(sub)` (LS-1, LS-10).
    Mem(Val),
    /// Pointer notation `P(...)` / `-P(...)` (LS-6 to LS-8, IX-3, IX-7).
    Ptr { vals: Vec<Val>, base: Option<Base>, neg: bool },
    /// `offset(HL)`, `offset(H*)` (IX-1, IX-5).
    Index { off: Val, base: Base },
    /// NOT(x) or °x.
    Not(Box<Atom>),
    /// DEC(A)
    Dec(Box<Atom>),
    /// PORT(n)
    Port(Val),
}

impl Atom {
    pub fn is_reg8(&self) -> bool {
        matches!(self, Atom::R(_))
    }
    /// B..L (a prototype register `b`).
    pub fn is_bl(&self) -> bool {
        matches!(self, Atom::R(c) if *c != 'A')
    }
}

impl fmt::Display for Atom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Atom::R(c) => write!(f, "{}", c),
            Atom::Pair(c) => write!(f, "{}", pair_name(*c)),
            Atom::SP => write!(f, "SP"),
            Atom::STK => write!(f, "STK"),
            Atom::M => write!(f, "(HL)"),
            Atom::Ind(c) => write!(f, "({})", pair_name(*c)),
            Atom::IndStk => write!(f, "(STK)"),
            Atom::IndHLA => write!(f, "(HL+A)"),
            Atom::Flag(n) => write!(f, "{}", n),
            Atom::F => write!(f, "F"),
            Atom::Num(n) => write!(f, "{}", n),
            Atom::Str(b) => {
                let v: Vec<String> = b.iter().map(|x| x.to_string()).collect();
                write!(f, "{}", v.join(","))
            }
            Atom::Mem(v) => write_mem(f, v),
            Atom::Ptr { vals, base, neg } => {
                if *neg {
                    write!(f, "-")?;
                }
                write!(f, "P(")?;
                for (i, v) in vals.iter().enumerate() {
                    if i > 0 {
                        write!(f, ",")?;
                    }
                    write_mem(f, v)?;
                }
                match base {
                    Some(Base::HL) => write!(f, "(HL)")?,
                    Some(Base::HStar) => write!(f, "(H*)")?,
                    None => {}
                }
                write!(f, ")")
            }
            Atom::Index { off, base } => {
                write_mem(f, off)?;
                match base {
                    Base::HL => write!(f, "(HL)"),
                    Base::HStar => write!(f, "(H*)"),
                }
            }
            Atom::Not(a) => write!(f, "NOT({})", a),
            Atom::Dec(a) => write!(f, "DEC({})", a),
            Atom::Port(v) => write!(f, "PORT({})", v),
        }
    }
}

/// Write a value as `label`, `label(k)`, `label1-label2`, `'ext'` or a number.
fn write_mem(f: &mut fmt::Formatter<'_>, v: &Val) -> fmt::Result {
    match v.syms.as_slice() {
        [] => write!(f, "{}", v.k),
        [(1, s)] => {
            match s {
                Sym::Label(n) => write!(f, "{}", n)?,
                Sym::Ext(n) => write!(f, "'{}'", n)?,
            }
            if v.k != 0 {
                write!(f, "({})", v.k)?;
            }
            Ok(())
        }
        _ => write!(f, "{}", v),
    }
}

pub fn pair_name(c: char) -> &'static str {
    match c {
        'B' => "BC",
        'D' => "DE",
        'H' => "HL",
        _ => "??",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    /// `**`
    And,
    /// `+*`
    Or,
    /// `-*`
    Xor,
    /// `<*`
    Shl,
    /// `>*`
    Shr,
    /// `/`
    Div,
    /// `*`
    Mul,
}

impl Op {
    pub fn text(self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Sub => "-",
            Op::And => "**",
            Op::Or => "+*",
            Op::Xor => "-*",
            Op::Shl => "<*",
            Op::Shr => ">*",
            Op::Div => "/",
            Op::Mul => "*",
        }
    }
}

/// A comma list of atoms (usually just one).
pub type Term = Vec<Atom>;

/// One operand or expression of a transfer chain.
#[derive(Debug, Clone, PartialEq)]
pub struct Elem {
    /// Leading unary minus on the first term (`-b:A`, `-n:A`).
    pub neg: bool,
    pub first: Term,
    pub ops: Vec<(Op, Term)>,
    /// `<work-register-list>` (XFR-6).
    pub work: Option<Vec<Atom>>,
}

impl Elem {
    pub fn atom(a: Atom) -> Elem {
        Elem { neg: false, first: vec![a], ops: vec![], work: None }
    }
    /// The single atom of a plain operand (no operators, no minus, one atom).
    pub fn single(&self) -> Option<&Atom> {
        if !self.neg && self.ops.is_empty() && self.first.len() == 1 {
            Some(&self.first[0])
        } else {
            None
        }
    }
    /// True if the work list names `r` (by its display text, e.g. "A", "HL", "F").
    pub fn uses(&self, r: &str) -> bool {
        self.work.as_ref().map_or(false, |w| w.iter().any(|a| a.to_string() == r))
    }
    pub fn work_text(&self) -> String {
        match &self.work {
            None => String::new(),
            Some(w) => {
                let v: Vec<String> = w.iter().map(|a| a.to_string()).collect();
                format!("<{}>", v.join(","))
            }
        }
    }
    /// The elem without its work list.
    pub fn bare(&self) -> Elem {
        let mut e = self.clone();
        e.work = None;
        e
    }
}

impl fmt::Display for Elem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.neg {
            write!(f, "-")?;
        }
        write_term(f, &self.first)?;
        for (op, t) in &self.ops {
            write!(f, "{}", op.text())?;
            write_term(f, t)?;
        }
        write!(f, "{}", self.work_text())
    }
}

fn write_term(f: &mut fmt::Formatter<'_>, t: &Term) -> fmt::Result {
    for (i, a) in t.iter().enumerate() {
        if i > 0 {
            write!(f, ",")?;
        }
        write!(f, "{}", a)?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
}

impl CmpOp {
    pub fn text(self) -> &'static str {
        match self {
            CmpOp::Eq => "=",
            CmpOp::Ne => "/=",
            CmpOp::Lt => "<",
            CmpOp::Gt => ">",
            CmpOp::Le => "<=",
            CmpOp::Ge => ">=",
        }
    }
}

/// The 8080 condition codes, named as in the modern MOL flag tests (FLW-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cond {
    NZ,
    Z,
    NC,
    C,
    PO,
    PE,
    P,
    M,
}

impl Cond {
    /// The 3-bit condition field of Jcc/Ccc/Rcc.
    pub fn code(self) -> u8 {
        match self {
            Cond::NZ => 0,
            Cond::Z => 1,
            Cond::NC => 2,
            Cond::C => 3,
            Cond::PO => 4,
            Cond::PE => 5,
            Cond::P => 6,
            Cond::M => 7,
        }
    }
    pub fn not(self) -> Cond {
        match self {
            Cond::NZ => Cond::Z,
            Cond::Z => Cond::NZ,
            Cond::NC => Cond::C,
            Cond::C => Cond::NC,
            Cond::PO => Cond::PE,
            Cond::PE => Cond::PO,
            Cond::P => Cond::M,
            Cond::M => Cond::P,
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Cond::NZ => "FNZ",
            Cond::Z => "FZ",
            Cond::NC => "FNC",
            Cond::C => "FC",
            Cond::PO => "FPO",
            Cond::PE => "FPE",
            Cond::P => "FSP",
            Cond::M => "FSM",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Test {
    /// A flag test; `via_a` for the `(A)` forms, which first set the flags from A (FLW-6).
    Flag { cond: Cond, via_a: bool },
    /// `lhs op rhs<work>?` (FLW-7 to FLW-13).
    Cmp { lhs: Atom, op: CmpOp, rhs: Atom, work: Option<Vec<Atom>> },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// A label of this module (or an absolute address given as a number).
    Label(Val),
    /// 'external-name' (calls only).
    Ext(String),
    /// A literal number (CALL(n)).
    Num(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataKind {
    B,
    W,
    P,
    BP,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DataEl {
    Val(Val),
    Str(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum LocName {
    Work,
    Named(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    /// e0:e1:...:en (a single elem is not a statement)
    Chain(Vec<Elem>),
    /// x:y/y:x
    Swap(Elem, Elem),
    /// `A<=>x` (compare; a basic instruction in the appendix's expansions)
    Compare(Atom),
    Jump(Target),
    /// /HL, /BC, /DE
    JumpPair(char),
    /// /(STK)
    JumpStk,
    /// /label0-labeln(A) (FLW-18)
    JumpTable { base: String, n: i64 },
    Call(Target),
    Rtn,
    Wait,
    Pause(i64),
    Cond(Test, Box<Stmt>),
    Group(Vec<Stmt>),
    Data { kind: DataKind, len: Option<i64>, list: Option<Vec<DataEl>> },
    /// ENTRY('name')
    EntryExt(String),
    /// ENTRY(n)
    EntryInt(i64),
    /// label ENTRY
    EntryInternal,
    Title(String),
    Options(Vec<String>),
    Location { name: LocName, align: i64 },
    File(String),
    End,
    /// `CALL 'XILA'` as written in the appendix's expansions (= CALL('XILA')).
    Nop,
}

// ---------------------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------------------

pub struct Parser<'a> {
    t: &'a [Tok],
    i: usize,
}

pub type PResult<T> = Result<T, String>;

impl<'a> Parser<'a> {
    pub fn new(t: &'a [Tok]) -> Self {
        Parser { t, i: 0 }
    }
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }
    fn peek_at(&self, k: usize) -> Option<&Tok> {
        self.t.get(self.i + k)
    }
    fn is_op(&self, op: &str) -> bool {
        matches!(self.peek(), Some(Tok::Op(o)) if *o == op)
    }
    fn is_op_at(&self, k: usize, op: &str) -> bool {
        matches!(self.peek_at(k), Some(Tok::Op(o)) if *o == op)
    }
    fn eat(&mut self, op: &str) -> bool {
        if self.is_op(op) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, op: &str) -> PResult<()> {
        if self.eat(op) {
            Ok(())
        } else {
            Err(format!("expected '{}'", op))
        }
    }
    pub fn at_end(&self) -> bool {
        self.i >= self.t.len()
    }

    /// An integer constant expression (DIR-12), as used inside statements: numbers, single
    /// characters, unary minus, + - * / and parentheses.
    pub fn int_expr(&mut self) -> PResult<i64> {
        let mut v = self.int_term()?;
        loop {
            if self.eat("+") {
                v += self.int_term()?;
            } else if self.is_op("-") {
                self.i += 1;
                v -= self.int_term()?;
            } else {
                return Ok(v);
            }
        }
    }
    fn int_term(&mut self) -> PResult<i64> {
        let mut v = self.int_unary()?;
        loop {
            if self.eat("*") {
                v *= self.int_unary()?;
            } else if self.is_op("/") && !self.is_op_at(1, "=") {
                self.i += 1;
                let d = self.int_unary()?;
                if d == 0 {
                    return Err("division by zero".into());
                }
                v /= d;
            } else {
                return Ok(v);
            }
        }
    }
    fn int_unary(&mut self) -> PResult<i64> {
        if self.eat("-") {
            return Ok(-self.int_unary()?);
        }
        match self.peek().cloned() {
            Some(Tok::Num(n)) => {
                self.i += 1;
                Ok(n)
            }
            Some(Tok::Str(s)) if s.len() == 1 => {
                self.i += 1;
                Ok(s[0] as i64)
            }
            Some(Tok::Op("(")) => {
                self.i += 1;
                let v = self.int_expr()?;
                self.expect(")")?;
                Ok(v)
            }
            _ => Err("expected an integer".into()),
        }
    }

    /// A label value: `label`, `label(sub)`, `'ext'`, a number, or `label1-label2`
    /// (the forms of an alist element, DIR-22, and of a pointer operand, LS-6 to LS-10).
    fn addr_val(&mut self) -> PResult<Val> {
        let v = self.addr_primary()?;
        // label1-label2 (LS-7, DIR-22); an offset is written as a subscript, label(n)
        if self.eat("-") {
            let w = self.addr_primary()?;
            let d = v.minus(&w);
            if d.syms.iter().any(|(c, _)| *c < 0) && !d.syms.iter().any(|(c, _)| *c > 0) {
                return Err("P(abs-rel) cannot be both negative and relocatable".into());
            }
            return Ok(d);
        }
        Ok(v)
    }
    fn addr_primary(&mut self) -> PResult<Val> {
        match self.peek().cloned() {
            Some(Tok::Name(n)) => {
                self.i += 1;
                let mut v = Val::label(&n);
                // label(sub): not when the parenthesis holds HL or H* (an index base)
                while self.is_op("(") && !self.index_base_ahead() {
                    self.i += 1;
                    let s = self.sub_val()?;
                    self.expect(")")?;
                    v = v.plus(&s);
                }
                Ok(v)
            }
            Some(Tok::Str(s)) => {
                self.i += 1;
                if s.len() == 1 {
                    Ok(Val::num(s[0] as i64))
                } else {
                    let name: String = s.iter().map(|&b| b as char).filter(|c| *c != ' ').collect();
                    Ok(Val::ext(&name))
                }
            }
            Some(Tok::Num(_)) | Some(Tok::Op("(")) | Some(Tok::Op("-")) => {
                let k = self.int_unary()?;
                let mut v = Val::num(k);
                while self.is_op("(") && !self.index_base_ahead() {
                    self.i += 1;
                    let s = self.sub_val()?;
                    self.expect(")")?;
                    v = v.plus(&s);
                }
                Ok(v)
            }
            _ => Err("expected a label".into()),
        }
    }
    /// A subscript: a number or a DUMMY label (`TABLE(OFFSET)`, LS-10).
    fn sub_val(&mut self) -> PResult<Val> {
        if let Some(Tok::Name(n)) = self.peek().cloned() {
            self.i += 1;
            return Ok(Val::label(&n));
        }
        Ok(Val::num(self.int_expr()?))
    }
    /// True if the next tokens are `(HL)` or `(H*)`.
    fn index_base_ahead(&self) -> bool {
        self.is_op("(")
            && matches!(self.peek_at(1), Some(Tok::Name(n)) if n == "HL" || n == "H")
            && (self.is_op_at(2, ")") || (self.is_op_at(2, "*") && self.is_op_at(3, ")")))
    }
    fn index_base(&mut self) -> PResult<Base> {
        self.expect("(")?;
        let b = match self.peek().cloned() {
            Some(Tok::Name(n)) if n == "HL" => {
                self.i += 1;
                Base::HL
            }
            Some(Tok::Name(n)) if n == "H" => {
                self.i += 1;
                self.expect("*")?;
                Base::HStar
            }
            _ => return Err("expected HL or H*".into()),
        };
        self.expect(")")?;
        Ok(b)
    }

    /// One atom of an operand.
    pub fn atom(&mut self) -> PResult<Atom> {
        let tok = self.peek().cloned().ok_or("expected an operand")?;
        match tok {
            Tok::Op("°") => {
                self.i += 1;
                Ok(Atom::Not(Box::new(self.atom()?)))
            }
            Tok::Op("(") => {
                // (HL) (BC) (DE) (STK)
                if let (Some(Tok::Name(n)), true) = (self.peek_at(1).cloned(), self.is_op_at(2, ")")) {
                    let a = match n.as_str() {
                        "HL" => Some(Atom::M),
                        "BC" => Some(Atom::Ind('B')),
                        "DE" => Some(Atom::Ind('D')),
                        "STK" => Some(Atom::IndStk),
                        _ => None,
                    };
                    if let Some(a) = a {
                        self.i += 3;
                        return Ok(a);
                    }
                }
                // (HL+A)
                if matches!(self.peek_at(1), Some(Tok::Name(n)) if n == "HL")
                    && self.is_op_at(2, "+")
                    && matches!(self.peek_at(3), Some(Tok::Name(n)) if n == "A")
                    && self.is_op_at(4, ")")
                {
                    self.i += 5;
                    return Ok(Atom::IndHLA);
                }
                // ( n ) as a grouped integer
                let k = self.int_unary()?;
                Ok(Atom::Num(k))
            }
            Tok::Num(_) => {
                let k = self.int_unary()?;
                if self.index_base_ahead() {
                    let base = self.index_base()?;
                    return Ok(Atom::Index { off: Val::num(k), base });
                }
                Ok(Atom::Num(k))
            }
            Tok::Str(s) => {
                self.i += 1;
                if s.len() == 1 {
                    Ok(Atom::Num(s[0] as i64))
                } else {
                    Ok(Atom::Str(s))
                }
            }
            Tok::Name(n) => {
                // keywords with an argument
                if self.is_op_at(1, "(") {
                    match n.as_str() {
                        "NOT" => {
                            self.i += 2;
                            let a = self.atom()?;
                            self.expect(")")?;
                            return Ok(Atom::Not(Box::new(a)));
                        }
                        "DEC" => {
                            self.i += 2;
                            let a = self.atom()?;
                            self.expect(")")?;
                            return Ok(Atom::Dec(Box::new(a)));
                        }
                        "PORT" => {
                            self.i += 2;
                            let v = self.int_expr()?;
                            self.expect(")")?;
                            return Ok(Atom::Port(Val::num(v)));
                        }
                        "P" => {
                            self.i += 2;
                            return self.pointer(false);
                        }
                        _ => {}
                    }
                }
                let reg = match n.as_str() {
                    "A" | "B" | "C" | "D" | "E" | "H" | "L" => Some(Atom::R(n.chars().next().unwrap())),
                    "BC" => Some(Atom::Pair('B')),
                    "DE" => Some(Atom::Pair('D')),
                    "HL" => Some(Atom::Pair('H')),
                    "SP" => Some(Atom::SP),
                    "STK" => Some(Atom::STK),
                    "FC" => Some(Atom::Flag("FC")),
                    "FZ" => Some(Atom::Flag("FZ")),
                    "FS" => Some(Atom::Flag("FS")),
                    "FP" => Some(Atom::Flag("FP")),
                    "FI" => Some(Atom::Flag("FI")),
                    "F" => Some(Atom::F),
                    _ => None,
                };
                if let Some(r) = reg {
                    // `H*` is only valid as an index base, handled by index_base.
                    self.i += 1;
                    return Ok(r);
                }
                // a label: memory operand, or an index offset
                let v = self.addr_primary()?;
                if self.index_base_ahead() {
                    let base = self.index_base()?;
                    return Ok(Atom::Index { off: v, base });
                }
                Ok(Atom::Mem(v))
            }
            Tok::Op("-") if matches!(self.peek_at(1), Some(Tok::Name(n)) if n == "P")
                && self.is_op_at(2, "(") =>
            {
                self.i += 3;
                self.pointer(true)
            }
            _ => Err(format!("{:?} is not a valid operand", tok)),
        }
    }

    /// The inside of `P(` ... `)`; the `P(` has been consumed.
    fn pointer(&mut self, neg: bool) -> PResult<Atom> {
        let mut vals = vec![self.addr_val()?];
        let mut base = None;
        if self.index_base_ahead() {
            base = Some(self.index_base()?);
        }
        while self.eat(",") {
            vals.push(self.addr_val()?);
        }
        self.expect(")")?;
        Ok(Atom::Ptr { vals, base, neg })
    }

    fn term(&mut self) -> PResult<Term> {
        let mut t = vec![self.atom_expanded()?];
        // flatten strings: 'AB' is 65,66 (LS-5)
        while self.eat(",") {
            t.push(self.atom_expanded()?);
        }
        let mut out = Vec::new();
        for a in t {
            match a {
                Atom::Str(s) => out.extend(s.iter().map(|&b| Atom::Num(b as i64))),
                a => out.push(a),
            }
        }
        Ok(out)
    }
    fn atom_expanded(&mut self) -> PResult<Atom> {
        self.atom()
    }

    fn op_ahead(&self) -> Option<Op> {
        let o = match self.peek() {
            Some(Tok::Op(o)) => *o,
            _ => return None,
        };
        Some(match o {
            "+" => Op::Add,
            "-" => Op::Sub,
            "**" => Op::And,
            "+*" => Op::Or,
            "-*" => Op::Xor,
            "<*" => Op::Shl,
            ">*" => Op::Shr,
            "*" => Op::Mul,
            // `/` is a divide only when a number follows (else it starts a swap's second half)
            "/" if matches!(self.peek_at(1), Some(Tok::Num(_))) => Op::Div,
            _ => return None,
        })
    }

    pub fn elem(&mut self) -> PResult<Elem> {
        let neg = if self.is_op("-") && !self.is_pointer_minus() {
            self.i += 1;
            true
        } else {
            false
        };
        let first = self.term()?;
        let mut ops = Vec::new();
        while let Some(op) = self.op_ahead() {
            self.i += 1;
            ops.push((op, self.term()?));
        }
        let work = self.work_list()?;
        Ok(Elem { neg, first, ops, work })
    }
    fn is_pointer_minus(&self) -> bool {
        matches!(self.peek_at(1), Some(Tok::Name(n)) if n == "P") && self.is_op_at(2, "(")
    }
    /// `<r,r,...>` if present.
    fn work_list(&mut self) -> PResult<Option<Vec<Atom>>> {
        if !self.is_op("<") {
            return Ok(None);
        }
        let save = self.i;
        self.i += 1;
        let mut w = Vec::new();
        loop {
            match self.atom() {
                Ok(a) => w.push(a),
                Err(_) => {
                    self.i = save;
                    return Ok(None);
                }
            }
            if self.eat(",") {
                continue;
            }
            if self.eat(">") {
                return Ok(Some(w));
            }
            self.i = save;
            return Ok(None);
        }
    }

    /// A whole statement (no conditional prefix; those are split off by the line layer).
    pub fn stmt(&mut self) -> PResult<Stmt> {
        if self.eat("/") {
            return self.jump();
        }
        if let Some(Tok::Name(n)) = self.peek().cloned() {
            if let Some(s) = self.verb(&n)? {
                return Ok(s);
            }
        }
        let first = self.elem()?;
        if self.eat("<=>") {
            // A<=>x
            if first.single() != Some(&Atom::R('A')) {
                return Err("only A can be compared with <=>".into());
            }
            let a = self.atom()?;
            return Ok(Stmt::Compare(a));
        }
        let mut chain = vec![first];
        while self.eat(":") {
            chain.push(self.elem()?);
        }
        if self.is_op("/") {
            // swap x:y/y:x
            self.i += 1;
            let mut second = vec![self.elem()?];
            while self.eat(":") {
                second.push(self.elem()?);
            }
            if chain.len() != 2 || second.len() != 2 {
                return Err("a swap has the form x:y/y:x".into());
            }
            if chain[0].bare() != second[1].bare() || chain[1].bare() != second[0].bare() {
                return Err("a swap has the form x:y/y:x".into());
            }
            return Ok(Stmt::Swap(chain[0].clone(), chain[1].clone()));
        }
        if chain.len() < 2 {
            return Err(format!("{} is not a valid statement", chain[0]));
        }
        Ok(Stmt::Chain(chain))
    }

    fn jump(&mut self) -> PResult<Stmt> {
        match self.peek().cloned() {
            Some(Tok::Name(n)) if n == "HL" || n == "BC" || n == "DE" => {
                self.i += 1;
                Ok(Stmt::JumpPair(n.chars().next().unwrap()))
            }
            Some(Tok::Op("(")) => {
                if matches!(self.peek_at(1), Some(Tok::Name(n)) if n == "STK") && self.is_op_at(2, ")") {
                    self.i += 3;
                    return Ok(Stmt::JumpStk);
                }
                Err("invalid jump".into())
            }
            Some(Tok::Name(n)) => {
                // /label0-labeln(A)
                if self.is_op_at(1, "-") {
                    if let Some(Tok::Name(m)) = self.peek_at(2).cloned() {
                        if self.is_op_at(3, "(")
                            && matches!(self.peek_at(4), Some(Tok::Name(a)) if a == "A")
                            && self.is_op_at(5, ")")
                        {
                            self.i += 6;
                            return jump_table(&n, &m);
                        }
                    }
                }
                let v = self.addr_val()?;
                Ok(Stmt::Jump(Target::Label(v)))
            }
            Some(Tok::Num(_)) => Err("a jump takes a label (an absolute address can be written B(195) W(n))".into()),
            Some(Tok::Str(_)) => Err("An external-name cannot be used as the target of a jump.".into()),
            _ => Err("invalid jump".into()),
        }
    }

    /// Statements that begin with a keyword. Returns None if `n` is not a keyword here.
    fn verb(&mut self, n: &str) -> PResult<Option<Stmt>> {
        let has_paren = self.is_op_at(1, "(");
        let only = self.t.len() == self.i + 1;
        let s = match n {
            "RTN" if only => {
                self.i += 1;
                Stmt::Rtn
            }
            "WAIT" if only => {
                self.i += 1;
                Stmt::Wait
            }
            "PAUSE" if only => {
                self.i += 1;
                Stmt::Pause(1)
            }
            "END" if only => {
                self.i += 1;
                Stmt::End
            }
            "ENTRY" if only => {
                self.i += 1;
                Stmt::EntryInternal
            }
            "B" | "W" | "P" | "BP" if only => {
                self.i += 1;
                Stmt::Data { kind: data_kind(n), len: None, list: None }
            }
            "PAUSE" if has_paren => {
                self.i += 2;
                let k = self.int_expr()?;
                self.expect(")")?;
                Stmt::Pause(k)
            }
            "CALL" if has_paren => {
                self.i += 2;
                let t = match self.peek().cloned() {
                    Some(Tok::Str(s)) => {
                        self.i += 1;
                        Target::Ext(ext_name(&s))
                    }
                    Some(Tok::Num(_)) => Target::Num(self.int_expr()?),
                    _ => Target::Label(self.addr_val()?),
                };
                self.expect(")")?;
                Stmt::Call(t)
            }
            "ENTRY" if has_paren => {
                self.i += 2;
                let s = match self.peek().cloned() {
                    Some(Tok::Str(s)) => {
                        self.i += 1;
                        Stmt::EntryExt(ext_name(&s))
                    }
                    _ => Stmt::EntryInt(self.int_expr()?),
                };
                self.expect(")")?;
                s
            }
            "TITLE" if has_paren => {
                self.i += 2;
                let s = match self.peek().cloned() {
                    Some(Tok::Str(s)) => {
                        self.i += 1;
                        s.iter().map(|&b| b as char).collect()
                    }
                    _ => return Err("TITLE('module name')".into()),
                };
                self.expect(")")?;
                Stmt::Title(s)
            }
            "FILE" if has_paren => {
                self.i += 2;
                let s = match self.peek().cloned() {
                    Some(Tok::Str(s)) => {
                        self.i += 1;
                        s.iter().map(|&b| b as char).collect()
                    }
                    _ => return Err("FILE('external-file-name')".into()),
                };
                self.expect(")")?;
                Stmt::File(s)
            }
            "OPTION" if has_paren => {
                self.i += 2;
                let mut v = Vec::new();
                loop {
                    match self.peek().cloned() {
                        Some(Tok::Name(k)) => {
                            self.i += 1;
                            v.push(k);
                        }
                        _ => return Err("OPTION(olist)".into()),
                    }
                    if !self.eat(",") {
                        break;
                    }
                }
                self.expect(")")?;
                Stmt::Options(v)
            }
            "LOCATION" if has_paren => {
                self.i += 2;
                let name = match self.peek().cloned() {
                    Some(Tok::Name(k)) if k == "WORK" => {
                        self.i += 1;
                        LocName::Work
                    }
                    Some(Tok::Str(s)) => {
                        self.i += 1;
                        LocName::Named(s.iter().map(|&b| b as char).collect())
                    }
                    _ => return Err("LOCATION(WORK) or LOCATION('location-name')".into()),
                };
                let align = if self.eat(",") { self.int_expr()? } else { 1 };
                self.expect(")")?;
                Stmt::Location { name, align }
            }
            "B" | "W" | "P" | "BP" if has_paren => {
                // B(clist) W(clist) P(alist) BP(alist): but P(...) may also start a pointer
                // operand (P(s):HL); a data statement is the whole statement.
                let save = self.i;
                self.i += 2;
                match self.data_list(data_kind(n)) {
                    Ok(list) if self.at_end() => Stmt::Data { kind: data_kind(n), len: None, list: Some(list) },
                    Ok(_) | Err(_) if n == "P" => {
                        self.i = save;
                        return Ok(None);
                    }
                    Ok(_) => return Err("unexpected text after the constant list".into()),
                    Err(e) => return Err(e),
                }
            }
            "CALL" if self.t.len() == self.i + 2 => {
                // `CALL 'XILA'` as printed in the appendix's expansions
                if let Some(Tok::Str(s)) = self.peek_at(1).cloned() {
                    self.i += 2;
                    Stmt::Call(Target::Ext(ext_name(&s)))
                } else {
                    return Ok(None);
                }
            }
            _ => {
                // B.n W.n B.n(clist) W.n(clist): tokenized as Name("B") ... no: "B.5" is
                // lexed by the line layer (see data_dot) before reaching here.
                return Ok(None);
            }
        };
        Ok(Some(s))
    }

    /// clist or alist, after the opening parenthesis; consumes the closing one.
    pub fn data_list(&mut self, kind: DataKind) -> PResult<Vec<DataEl>> {
        let mut v = Vec::new();
        loop {
            match (kind, self.peek().cloned()) {
                (DataKind::B | DataKind::W, Some(Tok::Str(s))) if s.len() != 1 || kind == DataKind::W => {
                    self.i += 1;
                    v.push(DataEl::Str(s));
                }
                (DataKind::B | DataKind::W, _) => v.push(DataEl::Val(Val::num(self.int_expr()?))),
                (DataKind::P | DataKind::BP, _) => v.push(DataEl::Val(self.addr_val()?)),
            }
            if !self.eat(",") {
                break;
            }
        }
        self.expect(")")?;
        Ok(v)
    }
}

fn data_kind(n: &str) -> DataKind {
    match n {
        "B" => DataKind::B,
        "W" => DataKind::W,
        "P" => DataKind::P,
        _ => DataKind::BP,
    }
}

/// An external name: the apostrophes are not stored and blanks are discarded (DIR-8).
pub fn ext_name(s: &[u8]) -> String {
    s.iter().map(|&b| b as char).filter(|c| *c != ' ').collect()
}

/// `/label0-labeln(A)`: both labels must be letters followed by digits, the same letters,
/// the first number 0 (E112).
fn jump_table(a: &str, b: &str) -> PResult<Stmt> {
    let split = |s: &str| {
        let p = s.find(|c: char| c.is_ascii_digit())?;
        let (l, d) = s.split_at(p);
        if l.is_empty() || !d.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        Some((l.to_string(), d.parse::<i64>().ok()?))
    };
    match (split(a), split(b)) {
        (Some((la, 0)), Some((lb, n))) if la == lb && n >= 0 => Ok(Stmt::JumpTable { base: la, n }),
        _ => Err(format!("E112 The indexed branch /{}-{}(A) is invalid.", a, b)),
    }
}

/// Parse a data statement written `B.n`, `W.n`, `B.n(clist)`, `W.n(clist)` (DIR-17). The
/// lexer reads `B.5` as nothing useful, so this is done on the raw text.
pub fn data_dot(text: &str) -> Option<PResult<Stmt>> {
    let (kind, rest) = if let Some(r) = text.strip_prefix("B.") {
        (DataKind::B, r)
    } else if let Some(r) = text.strip_prefix("W.") {
        (DataKind::W, r)
    } else {
        return None;
    };
    let (num, list) = match rest.find('(') {
        Some(p) => (&rest[..p], Some(&rest[p..])),
        None => (rest, None),
    };
    let toks = match tokenize(num) {
        Ok(t) => t,
        Err(e) => return Some(Err(e)),
    };
    let mut p = Parser::new(&toks);
    let len = match p.int_expr() {
        Ok(v) if p.at_end() => v,
        _ => return None,
    };
    let list = match list {
        None => None,
        Some(l) => {
            let toks = match tokenize(l) {
                Ok(t) => t,
                Err(e) => return Some(Err(e)),
            };
            let mut p = Parser::new(&toks);
            if !p.eat("(") {
                return Some(Err("expected '('".into()));
            }
            match p.data_list(kind) {
                Ok(v) if p.at_end() => Some(v),
                Ok(_) => return Some(Err("unexpected text after the constant list".into())),
                Err(e) => return Some(Err(e)),
            }
        }
    };
    Some(Ok(Stmt::Data { kind, len: Some(len), list }))
}

/// Parse a flag test (the text before `?`), FLW-3 and FLW-6. None if it is not a flag test.
pub fn flag_test(text: &str) -> Option<Test> {
    let mut s = text.replace(' ', "");
    let mut via_a = false;
    if s.contains("(A)") {
        via_a = true;
        s = s.replace("(A)", "");
    }
    let mut negate = false;
    if let Some(r) = s.strip_prefix('°') {
        negate = true;
        s = r.to_string();
    } else if s.starts_with("NOT(") && s.ends_with(')') {
        negate = true;
        s = s[4..s.len() - 1].to_string();
    }
    let c = match s.as_str() {
        "FZ" => Cond::Z,
        "FNZ" => Cond::NZ,
        "FC" => Cond::C,
        "FNC" => Cond::NC,
        "FSP" => Cond::P,
        "FSM" | "FSN" => Cond::M,
        "FPE" => Cond::PE,
        "FPO" => Cond::PO,
        // transitional forms
        "FZ/=0" => Cond::Z,
        "FZ/=1" => Cond::NZ,
        "FC/=0" => Cond::C,
        "FC/=1" => Cond::NC,
        "FS/=0" => Cond::M,
        "FS/=1" => Cond::P,
        "FP/=0" => Cond::PE,
        "FP/=1" => Cond::PO,
        // archaic forms (FS=1 is negative: p. 61, decision Q2)
        "FZ=1" => Cond::Z,
        "FZ=0" => Cond::NZ,
        "FC=1" => Cond::C,
        "FC=0" => Cond::NC,
        "FS=1" => Cond::M,
        "FS=0" => Cond::P,
        "FP=1" => Cond::PE,
        "FP=0" => Cond::PO,
        // a bare flag: true when set
        "FS" => Cond::M,
        "FP" => Cond::PE,
        _ => return None,
    };
    if via_a && matches!(c, Cond::C | Cond::NC) {
        return None; // (A) with a carry test is rejected (FLW-6)
    }
    let c = if negate { c.not() } else { c };
    Some(Test::Flag { cond: c, via_a })
}

/// Parse a comparison test `lhs op rhs<work>` (the text before `?`).
pub fn cmp_test(text: &str) -> PResult<Test> {
    let toks = tokenize(text)?;
    let mut p = Parser::new(&toks);
    let lhs = p.atom()?;
    let op = match p.peek() {
        Some(Tok::Op("=")) => CmpOp::Eq,
        Some(Tok::Op("/=")) => CmpOp::Ne,
        Some(Tok::Op("<")) => CmpOp::Lt,
        Some(Tok::Op(">")) => CmpOp::Gt,
        Some(Tok::Op("<=")) => CmpOp::Le,
        Some(Tok::Op(">=")) => CmpOp::Ge,
        _ => return Err(format!("E116 {} is not a valid comparison.", text)),
    };
    p.i += 1;
    let neg = p.eat("-");
    let mut rhs = p.atom()?;
    if neg {
        rhs = match rhs {
            Atom::Num(n) => Atom::Num(-n),
            _ => return Err(format!("E116 {} is not a valid comparison.", text)),
        };
    }
    let work = p.work_list()?;
    if !p.at_end() {
        return Err(format!("E116 {} is not a valid comparison.", text));
    }
    Ok(Test::Cmp { lhs, op, rhs, work })
}

/// Parse the text of one statement (no conditional prefix).
pub fn parse_stmt(text: &str) -> PResult<Stmt> {
    if let Some(r) = data_dot(text) {
        return r;
    }
    let toks = tokenize(text)?;
    if toks.is_empty() {
        return Err("empty statement".into());
    }
    let mut p = Parser::new(&toks);
    let s = p.stmt()?;
    if !p.at_end() {
        return Err(format!("{} is not a valid statement", text));
    }
    Ok(s)
}
