//! Code generation for executable statements (manual pp. 24-61 and the instruction-set
//! appendix, pp. 71-99).
//!
//! Basic instructions are encoded directly. Macro instructions are expanded, as in the
//! manual, into basic MOL statements, which are compiled in turn; most expansions below are
//! written as MOL text so that they can be read against the manual's "Expansions" columns.

use crate::source::{split_words, structure, Piece};
use crate::syntax::*;

/// One unit of generated object code.
#[derive(Debug, Clone, PartialEq)]
pub enum Emit {
    Byte(u8),
    /// An 8-bit value resolved at link time (low 8 bits).
    Val8(Val),
    /// A 16-bit value resolved at link time (low byte first).
    Val16(Val),
    /// Definition of an internal label at this point (for the skips of conditionals).
    Label(String),
}

/// The code generator for one statement field. `out` collects the code; `next_label`
/// numbers the internal labels of the module.
pub struct Gen<'a> {
    pub out: Vec<Emit>,
    pub next_label: &'a mut u32,
    /// Stack depth change (OPTION(STACK)).
    pub stack: i64,
}

pub type GResult = Result<(), String>;

fn r8(a: &Atom) -> Option<u8> {
    match a {
        Atom::R('B') => Some(0),
        Atom::R('C') => Some(1),
        Atom::R('D') => Some(2),
        Atom::R('E') => Some(3),
        Atom::R('H') => Some(4),
        Atom::R('L') => Some(5),
        Atom::M => Some(6),
        Atom::R('A') => Some(7),
        _ => None,
    }
}

fn rp(a: &Atom) -> Option<u8> {
    match a {
        Atom::Pair('B') => Some(0),
        Atom::Pair('D') => Some(1),
        Atom::Pair('H') => Some(2),
        Atom::SP => Some(3),
        _ => None,
    }
}

/// The high and low registers of a pair.
fn halves(p: char) -> (Atom, Atom) {
    match p {
        'B' => (Atom::R('B'), Atom::R('C')),
        'D' => (Atom::R('D'), Atom::R('E')),
        _ => (Atom::R('H'), Atom::R('L')),
    }
}

/// An immediate operand that is a byte or word value: n, -n, 'x', P(...), -P(...).
fn imm_val(e: &Elem) -> Option<Val> {
    if !e.ops.is_empty() || e.first.len() != 1 {
        return None;
    }
    let v = match &e.first[0] {
        Atom::Num(n) => Val::num(*n),
        Atom::Ptr { vals, base: None, neg } if vals.len() == 1 => {
            if *neg {
                vals[0].clone().neg()
            } else {
                vals[0].clone()
            }
        }
        _ => return None,
    };
    Some(if e.neg { v.neg() } else { v })
}

fn is_num(t: &Term, n: i64) -> bool {
    t.len() == 1 && t[0] == Atom::Num(n)
}

fn term_num(t: &Term) -> Option<i64> {
    match t.as_slice() {
        [Atom::Num(n)] => Some(*n),
        _ => None,
    }
}

/// log2 of a power of two between 2 and 128.
fn pow2(m: i64) -> Option<u32> {
    if (2..=128).contains(&m) && m & (m - 1) == 0 {
        Some(m.trailing_zeros())
    } else {
        None
    }
}

fn single_term(e: &Elem) -> Option<&Atom> {
    e.single()
}

impl<'a> Gen<'a> {
    pub fn new(next_label: &'a mut u32) -> Self {
        Gen { out: Vec::new(), next_label, stack: 0 }
    }

    fn b(&mut self, x: u8) {
        self.out.push(Emit::Byte(x));
    }
    fn w(&mut self, v: Val) {
        match v.as_num() {
            Some(n) => {
                self.b((n & 0xFF) as u8);
                self.b(((n >> 8) & 0xFF) as u8);
            }
            None => self.out.push(Emit::Val16(v)),
        }
    }
    fn v8(&mut self, v: Val) {
        match v.as_num() {
            Some(n) => self.b((n & 0xFF) as u8),
            None => self.out.push(Emit::Val8(v)),
        }
    }
    fn new_label(&mut self) -> String {
        *self.next_label += 1;
        format!("%{}", self.next_label)
    }
    fn here(&mut self, l: &str) {
        self.out.push(Emit::Label(l.to_string()));
    }

    /// Compile MOL text (one or more statements separated by blanks).
    pub fn t(&mut self, text: &str) -> GResult {
        let words = split_words(text)?;
        let pieces = structure(&words)?;
        self.pieces(&pieces)
    }

    /// Compile the statements of a line, applying the same-line compound transformations
    /// (WM-6 to WM-8, FLW-14).
    pub fn pieces(&mut self, pieces: &[Piece]) -> GResult {
        let mut parsed: Vec<PStmt> = Vec::new();
        for p in pieces {
            parsed.push(parse_piece(p)?);
        }
        compound_word_increment(&mut parsed);
        let mut prev_inc: Option<Atom> = None;
        for p in &parsed {
            self.pstmt(p, prev_inc.as_ref())?;
            prev_inc = inc_dec_target(p);
        }
        Ok(())
    }

    fn pstmt(&mut self, p: &PStmt, prev_inc: Option<&Atom>) -> GResult {
        match p {
            PStmt::S(s) => self.stmt(s),
            PStmt::Cond(test, body) => self.conditional(test, body, prev_inc),
            PStmt::Group(v) => {
                let mut prev: Option<Atom> = None;
                for x in v {
                    self.pstmt(x, prev.as_ref())?;
                    prev = inc_dec_target(x);
                }
                Ok(())
            }
        }
    }

    pub fn stmt(&mut self, s: &Stmt) -> GResult {
        match s {
            Stmt::Chain(es) => {
                for i in 0..es.len() - 1 {
                    let x = if i == 0 { es[0].clone() } else { es[i].bare() };
                    self.transfer(&x, &es[i + 1])?;
                }
                Ok(())
            }
            Stmt::Swap(x, y) => self.swap(x, y),
            Stmt::Compare(a) => self.alu(7, a),
            Stmt::Jump(Target::Label(v)) => {
                self.b(195);
                self.w(v.clone());
                Ok(())
            }
            Stmt::Jump(_) => Err("invalid jump".into()),
            Stmt::JumpPair('H') => {
                self.b(233);
                Ok(())
            }
            Stmt::JumpPair(c) => self.t(&format!("{}:STK RTN", pair_name(*c))),
            Stmt::JumpStk | Stmt::Rtn => {
                self.b(201);
                Ok(())
            }
            Stmt::JumpTable { base, n } => {
                // CALL('GN JUMP') B(n+1) P(label0,...,labeln) (FLW-18, p. 60)
                if !(1..=255).contains(n) {
                    return Err(format!("E112 The indexed branch /{}0-{}{}(A) is invalid.", base, base, n));
                }
                self.b(205);
                self.w(Val::ext("GNJUMP"));
                self.b((*n + 1) as u8);
                for k in 0..=*n {
                    self.w(Val::label(&format!("{}{}", base, k)));
                }
                Ok(())
            }
            Stmt::Call(t) => self.call(t, None),
            Stmt::Wait => {
                self.b(118);
                Ok(())
            }
            Stmt::Pause(n) => {
                if *n < 1 {
                    return Err("PAUSE(n) needs n of at least 1".into());
                }
                for _ in 0..*n {
                    self.b(0);
                }
                Ok(())
            }
            Stmt::Nop => Ok(()),
            _ => Err("this statement is not executable".into()),
        }
    }

    fn call(&mut self, t: &Target, cond: Option<Cond>) -> GResult {
        let op = match cond {
            None => 205,
            Some(c) => 0xC4 | (c.code() << 3),
        };
        match t {
            // CALL(n), n = 0..7: restart (p. 53; decision Q1)
            Target::Num(n) if cond.is_none() && (0..=7).contains(n) => {
                self.b(0xC7 | ((*n as u8) << 3));
            }
            Target::Num(n) => {
                self.b(op);
                self.w(Val::num(*n));
            }
            Target::Label(v) => {
                self.b(op);
                self.w(v.clone());
            }
            Target::Ext(n) => {
                self.b(op);
                self.w(Val::ext(n));
            }
        }
        Ok(())
    }

    // -----------------------------------------------------------------------------------
    // Conditional statements (FLW-3 to FLW-16)
    // -----------------------------------------------------------------------------------

    fn conditional(&mut self, test: &Test, body: &PStmt, prev_inc: Option<&Atom>) -> GResult {
        // `lexp? /label`, `lexp? CALL(x)`, `lexp? RTN` with one flag: a single instruction.
        let mut test = test.clone();
        // FLW-14: r+1:r r=0? ... uses the flags of the increment.
        if let (Some(r), Test::Cmp { lhs, op, rhs: Atom::Num(0), work: None }) = (prev_inc, &test) {
            if lhs == r && matches!(op, CmpOp::Eq | CmpOp::Ne) {
                let cond = if *op == CmpOp::Eq { Cond::Z } else { Cond::NZ };
                test = Test::Flag { cond, via_a: false };
            }
        }
        match body {
            PStmt::S(Stmt::Jump(Target::Label(v))) => self.branch(&test, true, v.clone()),
            PStmt::S(Stmt::Call(t)) => {
                if let Some(c) = self.single_cond(&test)? {
                    return self.call(t, Some(c));
                }
                self.skip_unless(&test, |g| g.call(t, None))
            }
            PStmt::S(Stmt::Rtn) | PStmt::S(Stmt::JumpStk) => {
                if let Some(c) = self.single_cond(&test)? {
                    self.b(0xC0 | (c.code() << 3));
                    return Ok(());
                }
                self.skip_unless(&test, |g| {
                    g.b(201);
                    Ok(())
                })
            }
            _ => {
                let body = body.clone();
                self.skip_unless(&test, move |g| g.pstmt(&body, None))
            }
        }
    }

    /// If the test sets up the flags and then needs one condition, emit the setup and return
    /// that condition.
    fn single_cond(&mut self, test: &Test) -> Result<Option<Cond>, String> {
        match self.test_plan(test)? {
            Plan::One(setup, c) => {
                self.t(&setup)?;
                Ok(Some(c))
            }
            _ => Ok(None),
        }
    }

    /// `test? stmt` where stmt is not a jump: jump past stmt when the test is false
    /// (decision Q3).
    fn skip_unless(&mut self, test: &Test, body: impl FnOnce(&mut Self) -> GResult) -> GResult {
        let past = self.new_label();
        self.branch(test, false, Val::label(&past))?;
        body(self)?;
        self.here(&past);
        Ok(())
    }

    /// Jump to `target` if the test is `sense`.
    fn branch(&mut self, test: &Test, sense: bool, target: Val) -> GResult {
        let jcc = |g: &mut Self, c: Cond, t: &Val| {
            g.b(0xC2 | (c.code() << 3));
            g.w(t.clone());
        };
        match self.test_plan(test)? {
            Plan::One(setup, c) => {
                self.t(&setup)?;
                jcc(self, if sense { c } else { c.not() }, &target);
            }
            // true if all conditions hold (each with its own setup)
            Plan::All(steps) => {
                if sense {
                    let past = self.new_label();
                    let n = steps.len();
                    for (k, (setup, c)) in steps.into_iter().enumerate() {
                        self.t(&setup)?;
                        if k + 1 < n {
                            jcc(self, c.not(), &Val::label(&past));
                        } else {
                            jcc(self, c, &target);
                        }
                    }
                    self.here(&past);
                } else {
                    for (setup, c) in steps {
                        self.t(&setup)?;
                        jcc(self, c.not(), &target);
                    }
                }
            }
            // true if any condition holds
            Plan::Any(steps) => {
                if sense {
                    for (setup, c) in steps {
                        self.t(&setup)?;
                        jcc(self, c, &target);
                    }
                } else {
                    let past = self.new_label();
                    let n = steps.len();
                    for (k, (setup, c)) in steps.into_iter().enumerate() {
                        self.t(&setup)?;
                        if k + 1 < n {
                            jcc(self, c, &Val::label(&past));
                        } else {
                            jcc(self, c.not(), &target);
                        }
                    }
                    self.here(&past);
                }
            }
        }
        Ok(())
    }

    /// How a test is compiled: setup code (MOL text) and the condition(s) to test.
    fn test_plan(&mut self, test: &Test) -> Result<Plan, String> {
        match test {
            Test::Flag { cond, via_a } => {
                let setup = if *via_a { "0:FC<F>" } else { "" };
                Ok(Plan::One(setup.into(), *cond))
            }
            Test::Cmp { lhs, op, rhs, work } => cmp_plan(lhs, *op, rhs, work.as_deref()),
        }
    }

    // -----------------------------------------------------------------------------------
    // Swaps (XFR-7, XFR-8, STK-6)
    // -----------------------------------------------------------------------------------

    fn swap(&mut self, x: &Elem, y: &Elem) -> GResult {
        let (a, b) = match (single_term(x), single_term(y)) {
            (Some(a), Some(b)) => (a.clone(), b.clone()),
            _ => return Err("invalid swap".into()),
        };
        let name = |a: &Atom| a.to_string();
        let key = {
            let mut v = [name(&a), name(&b)];
            v.sort();
            format!("{}/{}", v[0], v[1])
        };
        match key.as_str() {
            "DE/HL" => self.b(235),
            "HL/STK" => self.b(227),
            "BC/HL" => self.t("BC:STK STK:HL/HL:STK STK:BC")?,
            "BC/DE" => self.t("DE:HL/HL:DE BC:STK STK:HL/HL:STK STK:BC DE:HL/HL:DE")?,
            "DE/STK" => self.t("DE:HL/HL:DE STK:HL/HL:STK DE:HL/HL:DE")?,
            "BC/STK" => self.t("STK:HL/HL:STK BC:STK STK:HL/HL:STK STK:BC STK:HL/HL:STK")?,
            _ => return Err(format!("E109 {}:{}/{}:{} is not a valid statement.", a, b, b, a)),
        }
        Ok(())
    }

    // -----------------------------------------------------------------------------------
    // Transfers
    // -----------------------------------------------------------------------------------

    fn mov(&mut self, d: u8, s: u8) {
        self.b(0x40 | (d << 3) | s);
    }

    fn alu(&mut self, op: u8, a: &Atom) -> GResult {
        // op: 0 ADD 1 ADC 2 SUB 3 SBB 4 ANA 5 XRA 6 ORA 7 CMP
        if let Some(r) = r8(a) {
            self.b(0x80 | (op << 3) | r);
            return Ok(());
        }
        match a {
            Atom::Num(n) => {
                self.b(0xC6 | (op << 3));
                self.byte_imm(Val::num(*n))
            }
            Atom::Ptr { vals, base: None, neg } if vals.len() == 1 => {
                self.b(0xC6 | (op << 3));
                let v = if *neg { vals[0].clone().neg() } else { vals[0].clone() };
                self.byte_imm(v)
            }
            _ => Err(format!("E104 {} is not a valid operand.", a)),
        }
    }

    fn byte_imm(&mut self, v: Val) -> GResult {
        if let Some(n) = v.as_num() {
            if !(-256..=255).contains(&n) {
                return Err(format!("E104 {} is not a valid operand.", n));
            }
            self.b(n as u8);
        } else {
            self.v8(v);
        }
        Ok(())
    }

    fn transfer(&mut self, x: &Elem, y: &Elem) -> GResult {
        // x<y>:z is x:z (XFR-9): the destination's work list belongs to this statement.
        let ys = match y.first.as_slice() {
            [a] if y.ops.is_empty() && !y.neg => Some(a.clone()),
            _ => None,
        };
        // comma lists on the destination: STK:HL,DE,BC,A and shifts with A,FC / FC,A
        let neg_imm = x.neg && matches!(x.first.as_slice(), [Atom::Num(_)] | [Atom::Ptr { .. }]);
        if x.ops.is_empty() && (!x.neg || neg_imm) {
            if let Some(d) = &ys {
                if x.first.len() == 1 {
                    let s = x.first[0].clone();
                    return self.simple(&s, d, x, y);
                }
                return self.from_list(x, d, y);
            }
            if x.first == [Atom::STK] && y.ops.is_empty() {
                // STK:HL,DE,BC,A
                for a in &y.first {
                    self.pop(a)?;
                }
                return Ok(());
            }
            return Err(format!("E109 {}:{} is not a valid statement.", x, y));
        }
        let d = match ys {
            Some(d) => d,
            None => return self.shift_with_carry(x, y),
        };
        self.expression(x, &d, y)
    }

    fn push(&mut self, a: &Atom) -> GResult {
        let code = match a {
            Atom::R('A') => 3,
            Atom::Pair(c) => rp(&Atom::Pair(*c)).unwrap(),
            _ => return Err(format!("E104 {} is not a valid operand.", a)),
        };
        self.b(0xC5 | (code << 4));
        self.stack += 2;
        Ok(())
    }
    fn pop(&mut self, a: &Atom) -> GResult {
        let code = match a {
            Atom::R('A') => 3,
            Atom::Pair(c) => rp(&Atom::Pair(*c)).unwrap(),
            _ => return Err(format!("E104 {} is not a valid operand.", a)),
        };
        self.b(0xC1 | (code << 4));
        self.stack -= 2;
        Ok(())
    }

    /// A comma list as the source: pushes (A,BC,DE,HL:STK), two-byte immediates (m,n:rr),
    /// FC,FC,...:A.
    fn from_list(&mut self, x: &Elem, d: &Atom, _y: &Elem) -> GResult {
        let l = &x.first;
        if *d == Atom::STK {
            for a in l {
                self.push(a)?;
            }
            return Ok(());
        }
        if *d == Atom::R('A') && l.len() == 8 && l.iter().all(|a| *a == Atom::Flag("FC")) {
            self.b(159);
            return Ok(());
        }
        if l.len() == 2 {
            if let Some(p) = rp(d) {
                // m,n:rr: m to the high register, n to the low one (LS-4); P(l1,l2) likewise
                let hi = list_byte(&l[0])?;
                let lo = list_byte(&l[1])?;
                self.b(0x01 | (p << 4));
                self.byte_imm(lo)?;
                self.byte_imm(hi)?;
                return Ok(());
            }
        }
        Err(format!("E109 {}:{} is not a valid statement.", x, d))
    }

    /// x:y where both sides are single operands.
    fn simple(&mut self, s: &Atom, d: &Atom, x: &Elem, y: &Elem) -> GResult {
        let work_x: Vec<Atom> = x.work.clone().unwrap_or_default();
        let work_all: Vec<Atom> = work_x.iter().cloned().chain(y.work.clone().unwrap_or_default()).collect();
        let wx = |r: &str| work_all.iter().any(|a| a.to_string() == r);
        let wy = |r: &str| y.uses(r);
        // register to register, and through (HL)
        if let (Some(sr), Some(dr)) = (r8(s), r8(d)) {
            if sr == 6 && dr == 6 {
                return Err("E109 (HL):(HL) is not a valid statement.".into());
            }
            self.mov(dr, sr);
            return Ok(());
        }
        match (s, d) {
            // NOT(A):A, °A:A (XFR-4); NOT(FC):FC (ARI-17)
            (Atom::Not(a), Atom::R('A')) if **a == Atom::R('A') => {
                self.b(47);
                return Ok(());
            }
            (Atom::Not(a), Atom::Flag("FC")) if **a == Atom::Flag("FC") => {
                self.b(63);
                return Ok(());
            }
            (Atom::Dec(a), Atom::R('A')) if **a == Atom::R('A') => {
                self.b(39);
                return Ok(());
            }
            (Atom::Num(1), Atom::Flag("FC")) => {
                self.b(55);
                return Ok(());
            }
            (Atom::Num(0), Atom::Flag("FC")) => {
                if wy("F") {
                    self.b(183); // 0:FC<F> = ORA A
                } else {
                    self.b(55);
                    self.b(63);
                }
                return Ok(());
            }
            (Atom::Num(1), Atom::Flag("FI")) => {
                self.b(251);
                return Ok(());
            }
            (Atom::Num(0), Atom::Flag("FI")) => {
                self.b(243);
                return Ok(());
            }
            (Atom::R('A'), Atom::Port(v)) => {
                self.b(211);
                return self.byte_imm(v.clone());
            }
            (Atom::Port(v), Atom::R('A')) => {
                self.b(219);
                return self.byte_imm(v.clone());
            }
            // 0:A is the one-byte XRA A (p. 73)
            (Atom::Num(0), Atom::R('A')) => {
                self.b(175);
                return Ok(());
            }
            _ => {}
        }
        // immediates to registers
        if let Some(v) = imm_val(x) {
            if let Some(dr) = r8(d) {
                self.b(0x06 | (dr << 3));
                return self.byte_imm(v);
            }
            if let Some(p) = rp(d) {
                self.b(0x01 | (p << 4));
                self.w(v);
                return Ok(());
            }
        }
        match (s, d) {
            // pointers with two addresses or an index (LS-8, IX-3, IX-7)
            (Atom::Ptr { vals, base: None, neg: false }, _) if vals.len() == 2 => {
                if let Some(p) = rp(d) {
                    self.b(0x01 | (p << 4));
                    self.v8(vals[1].clone());
                    self.v8(vals[0].clone());
                    return Ok(());
                }
            }
            (Atom::Ptr { vals, base: Some(Base::HStar), neg: false }, Atom::Pair(p)) if vals.len() == 1 => {
                let off = imm_text(&vals[0]);
                return match p {
                    'B' => self.t(&format!("{}:C H:B", off)),
                    'D' => self.t(&format!("{}:E H:D", off)),
                    _ => self.t(&format!("{}:L", off)),
                };
            }
            (Atom::Ptr { vals, base: Some(Base::HStar), neg: false }, Atom::R('L')) if vals.len() == 1 => {
                return self.t(&format!("{}:L", imm_text(&vals[0])));
            }
            (Atom::Ptr { vals, base: Some(Base::HL), neg: false }, Atom::Pair(p)) if vals.len() == 1 => {
                let off = word_imm_text(&vals[0]);
                return match p {
                    'B' => self.t(&format!("HL:STK {}:BC HL+BC:HL STK:HL/HL:STK STK:BC", off)),
                    'D' => self.t(&format!("DE:HL/HL:DE {}:HL HL+DE:HL DE:HL/HL:DE", off)),
                    _ => self.t(&format!("DE:STK {}:DE HL+DE:HL STK:DE", off)),
                };
            }
            // direct addressing (LS-1, WM-2)
            (Atom::Mem(v), Atom::R('A')) => {
                self.b(58);
                self.w(v.clone());
                return Ok(());
            }
            (Atom::R('A'), Atom::Mem(v)) => {
                self.b(50);
                self.w(v.clone());
                return Ok(());
            }
            (Atom::Mem(v), Atom::Pair('H')) => {
                self.b(42);
                self.w(v.clone());
                return Ok(());
            }
            (Atom::Pair('H'), Atom::Mem(v)) => {
                self.b(34);
                self.w(v.clone());
                return Ok(());
            }
            (Atom::Mem(_), Atom::Pair('B')) => return self.t(&format!("HL:STK {}:HL H:B L:C STK:HL", s)),
            (Atom::Mem(_), Atom::Pair('D')) => return self.t(&format!("DE:HL/HL:DE {}:HL DE:HL/HL:DE", s)),
            (Atom::Pair('B'), Atom::Mem(_)) => return self.t(&format!("HL:STK B:H C:L HL:{} STK:HL", d)),
            (Atom::Pair('D'), Atom::Mem(_)) => return self.t(&format!("DE:HL/HL:DE HL:{} DE:HL/HL:DE", d)),
            (Atom::Mem(_), _) | (_, Atom::Mem(_)) => {
                return Err(format!(
                    "E109 {}:{} is not a valid statement (a byte goes through A: {}:A:{}).",
                    s, d, s, d
                ))
            }
            // indirect through BC and DE (LS-2)
            (Atom::Ind(p), Atom::R('A')) => {
                self.b(if *p == 'B' { 10 } else { 26 });
                return Ok(());
            }
            (Atom::R('A'), Atom::Ind(p)) => {
                self.b(if *p == 'B' { 2 } else { 18 });
                return Ok(());
            }
            // stack (STK-1 to STK-4)
            (_, Atom::STK) => return self.push(s),
            (Atom::STK, _) => return self.pop(d),
            (Atom::Pair('H'), Atom::SP) => {
                self.b(249);
                return Ok(());
            }
            (Atom::SP, Atom::Pair('H')) => return self.t("0:HL HL+SP:HL"),
            _ => {}
        }
        // word loads and stores through an index register (WM-3, WM-4)
        if let Some(r) = self.word_indirect(s, d, &work_x, y)? {
            return r;
        }
        // indexed loads and stores (IX-1 to IX-6)
        if let Some(r) = self.indexed(s, d, y)? {
            return r;
        }
        // register pairs in register transfers (XFR-5, XFR-7)
        match (s, d) {
            (Atom::Pair(a), Atom::Pair(b)) => {
                if a == b {
                    return Ok(());
                }
                // DE:HL<DE>, HL:DE<HL> = swap
                if (*a == 'D' && *b == 'H' && wx("DE")) || (*a == 'H' && *b == 'D' && wx("HL")) {
                    self.b(235);
                    return Ok(());
                }
                let (sh, sl) = halves(*a);
                let (dh, dl) = halves(*b);
                return self.t(&format!("{}:{} {}:{}", sh, dh, sl, dl));
            }
            (Atom::R(_), Atom::Pair(b)) => {
                let (dh, dl) = halves(*b);
                if *s != dl {
                    self.t(&format!("{}:{}", s, dl))?;
                }
                return self.t(&format!("0:{}", dh));
            }
            (Atom::Pair(a), Atom::R(_)) => {
                let (_, sl) = halves(*a);
                if sl != *d {
                    return self.t(&format!("{}:{}", sl, d));
                }
                return Ok(());
            }
            _ => {}
        }
        Err(format!("E109 {}:{} is not a valid statement.", x, y))
    }

    /// (HL):rr, (DE):rr<A>, (BC):rr<A>, rr:(HL), rr:(DE)<A>, rr:(BC)<A> (WM-3 to WM-5).
    fn word_indirect(&mut self, s: &Atom, d: &Atom, wx: &[Atom], y: &Elem) -> Result<Option<GResult>, String> {
        let has = |w: &[Atom], r: &str| w.iter().any(|a| a.to_string() == r);
        let wl: Vec<Atom> = wx.iter().cloned().chain(y.work.clone().unwrap_or_default()).collect();
        let w = |r: &str| has(&wl, r);
        let text = match (s, d) {
            (Atom::M, Atom::Pair('H')) => {
                // (HL):HL<r>, r = A..E
                let r = wl.iter().find(|a| matches!(a, Atom::R(c) if "ABCDE".contains(*c)));
                match r {
                    Some(r) => format!("(HL):{r} HL+1:HL (HL):H {r}:L"),
                    None => return Err("E122 (HL):HL needs a work register: (HL):HL<r>.".into()),
                }
            }
            (Atom::M, Atom::Pair(p)) => {
                let (h, l) = halves(*p);
                if w("HL") {
                    format!("(HL):{l} HL+1:HL (HL):{h}")
                } else {
                    format!("(HL):{l} HL+1:HL (HL):{h} HL-1:HL")
                }
            }
            (Atom::Ind(i), Atom::Pair(p)) if i != p => {
                if !w("A") {
                    return Err(format!("E122 ({}):{} needs <A>.", pair_name(*i), pair_name(*p)));
                }
                let (h, l) = halves(*p);
                let ix = pair_name(*i);
                // the low byte first (decision Q4, the appendix's order)
                if w(ix) {
                    format!("({ix}):A A:{l} {ix}+1:{ix} ({ix}):A A:{h}")
                } else {
                    format!("({ix}):A A:{l} {ix}+1:{ix} ({ix}):A A:{h} {ix}-1:{ix}")
                }
            }
            (Atom::Pair('H'), Atom::M) => {
                if !w("A") {
                    return Err("E122 HL:(HL) needs <A>.".into());
                }
                if w("HL") {
                    "H:A L:(HL) HL+1:HL A:(HL)".to_string()
                } else {
                    "H:A L:(HL) HL+1:HL A:(HL) HL-1:HL".to_string()
                }
            }
            (Atom::Pair(p), Atom::M) => {
                let (h, l) = halves(*p);
                if w("HL") {
                    format!("{l}:(HL) HL+1:HL {h}:(HL)")
                } else {
                    format!("{l}:(HL) HL+1:HL {h}:(HL) HL-1:HL")
                }
            }
            (Atom::Pair(p), Atom::Ind(i)) => {
                if !w("A") {
                    return Err(format!("E122 {}:({}) needs <A>.", pair_name(*p), pair_name(*i)));
                }
                let (h, l) = halves(*p);
                let ix = pair_name(*i);
                if w(ix) {
                    format!("{l}:A A:({ix}) {h}:A {ix}+1:{ix} A:({ix})")
                } else {
                    format!("{l}:A A:({ix}) {h}:A {ix}+1:{ix} A:({ix}) {ix}-1:{ix}")
                }
            }
            _ => return Ok(None),
        };
        Ok(Some(self.t(&text)))
    }

    /// Indexed loads and stores (IX-1, IX-2, IX-5, IX-6).
    fn indexed(&mut self, s: &Atom, d: &Atom, y: &Elem) -> Result<Option<GResult>, String> {
        let reg_name = |a: &Atom| -> Option<String> {
            match a {
                Atom::R(c) => Some(c.to_string()),
                Atom::Pair(c) => Some(pair_name(*c).to_string()),
                _ => None,
            }
        };
        match (s, d) {
            // archaic forms: the offset is in A (IX-9, IX-10)
            (Atom::IndHLA, r) => {
                let n = reg_name(r).filter(|n| n != "SP").ok_or_else(|| format!("E104 {} is not a valid operand.", r))?;
                self.b(205);
                self.w(Val::ext(&format!("XL{}", n)));
                Ok(Some(Ok(())))
            }
            (r, Atom::IndHLA) => {
                let n = reg_name(r).filter(|n| ["B", "C", "D", "E", "BC", "DE"].contains(&n.as_str()));
                let n = n.ok_or_else(|| format!("E104 {} is not a valid operand.", r))?;
                self.b(205);
                self.w(Val::ext(&format!("XS{}", n)));
                Ok(Some(Ok(())))
            }
            (Atom::Index { off, base: Base::HL }, r) => {
                let n = reg_name(r).ok_or_else(|| format!("E104 {} is not a valid operand.", r))?;
                self.b(205);
                self.w(Val::ext(&format!("XIL{}", n)));
                self.byte_imm(off.clone())?;
                Ok(Some(Ok(())))
            }
            (r, Atom::Index { off, base: Base::HL }) => {
                let n = reg_name(r).ok_or_else(|| format!("E104 {} is not a valid operand.", r))?;
                self.b(205);
                self.w(Val::ext(&format!("XIS{}", n)));
                self.byte_imm(off.clone())?;
                Ok(Some(Ok(())))
            }
            (Atom::Index { off, base: Base::HStar }, r) => {
                let o = imm_text(off);
                let text = match r {
                    Atom::R('L') => format!("{o}:L (HL):L"),
                    Atom::R(c) => {
                        if !y.uses("L") {
                            return Err(format!("E122 {}(H*):{} needs <L>.", off, c));
                        }
                        format!("{o}:L (HL):{c}")
                    }
                    Atom::Pair('H') => format!("{o}:L DE:STK (HL):E L+1:L (HL):D DE:HL/HL:DE STK:DE"),
                    Atom::Pair(p) => {
                        if !y.uses("L") {
                            return Err(format!("E122 {}(H*):{} needs <L>.", off, pair_name(*p)));
                        }
                        let (h, l) = halves(*p);
                        format!("{o}:L (HL):{l} L+1:L (HL):{h}")
                    }
                    _ => return Err(format!("E104 {} is not a valid operand.", r)),
                };
                Ok(Some(self.t(&text)))
            }
            (r, Atom::Index { off, base: Base::HStar }) => {
                let o = imm_text(off);
                if !y.uses("L") {
                    return Err(format!("E122 {}:{}(H*) needs <L>.", r, off));
                }
                let text = match r {
                    Atom::Num(n) => format!("{o}:L {n}:(HL)"),
                    Atom::R('L') => format!("DE:STK L:E {o}:L E:(HL) STK:DE"),
                    Atom::R(c) => format!("{o}:L {c}:(HL)"),
                    Atom::Pair('H') => format!("DE:STK L:E {o}:L E:(HL) L+1:L H:(HL) STK:DE"),
                    Atom::Pair(p) => {
                        let (h, l) = halves(*p);
                        format!("{o}:L {l}:(HL) L+1:L {h}:(HL)")
                    }
                    _ => return Err(format!("E104 {} is not a valid operand.", r)),
                };
                Ok(Some(self.t(&text)))
            }
            _ => Ok(None),
        }
    }

    // -----------------------------------------------------------------------------------
    // Expressions on the left: arithmetic, logic, shifts (LOG, ARI)
    // -----------------------------------------------------------------------------------

    /// Shifts whose destination is a comma list: A,FC<*n:FC,A and FC,A>*n:A,FC (LOG-3, LOG-4).
    fn shift_with_carry(&mut self, x: &Elem, y: &Elem) -> GResult {
        let fc = Atom::Flag("FC");
        let a = Atom::R('A');
        if x.ops.len() == 1 && !x.neg && y.ops.is_empty() {
            let (op, t) = &x.ops[0];
            if let Some(n) = term_num(t) {
                if (1..=7).contains(&n) {
                    if *op == Op::Shl && x.first == [a.clone(), fc.clone()] && y.first == [fc.clone(), a.clone()] {
                        for _ in 0..n {
                            self.b(23);
                        }
                        return Ok(());
                    }
                    if *op == Op::Shr && x.first == [fc.clone(), a.clone()] && y.first == [a, fc] {
                        for _ in 0..n {
                            self.b(31);
                        }
                        return Ok(());
                    }
                }
            }
        }
        Err(format!("E109 {}:{} is not a valid statement.", x, y))
    }

    /// x:d where x has operators (or a leading minus).
    fn expression(&mut self, x: &Elem, d: &Atom, y: &Elem) -> GResult {
        let first = match x.first.as_slice() {
            [a] => a.clone(),
            _ => return Err(format!("E109 {}:{} is not a valid statement.", x, y)),
        };
        let a = Atom::R('A');
        let work_a = y.uses("A") || x.uses("A");
        // sign inversion (ARI-7)
        if x.neg {
            if !x.ops.is_empty() {
                return Err(format!("E109 {}:{} is not a valid statement.", x, y));
            }
            return self.negate(&first, d, work_a);
        }
        // carry arithmetic: A+FC+x:A, A-FC-x:A (ARI-1)
        if first == a && *d == a && x.ops.len() == 2 && x.ops[0].1 == [Atom::Flag("FC")] {
            let (o1, _) = x.ops[0];
            let (o2, t) = &x.ops[1];
            if o1 == *o2 && (o1 == Op::Add || o1 == Op::Sub) && t.len() == 1 {
                if t[0] == a {
                    return Err("E109 the carry forms take a register other than A.".into());
                }
                return self.alu(if o1 == Op::Add { 1 } else { 3 }, &t[0]);
            }
        }
        // single-operation forms with special meanings
        if x.ops.len() == 1 {
            let (op, t) = &x.ops[0];
            if let Some(n) = term_num(t) {
                match op {
                    Op::Add | Op::Sub => {
                        if let Some(r) = self.increment(&first, *op == Op::Add, n, d, y)? {
                            return r;
                        }
                    }
                    Op::Div => return self.divide(&first, n, d, y, x),
                    Op::Mul => {
                        if let (Some(k), true) = (pow2(n), first == *d) {
                            match d {
                                Atom::R('A') => {
                                    for _ in 0..k {
                                        self.b(135);
                                    }
                                    return Ok(());
                                }
                                Atom::Pair('H') => {
                                    for _ in 0..k {
                                        self.b(41);
                                    }
                                    return Ok(());
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
            // register-pair additions and the HL forms
            if let Some(r) = self.pair_arith(&first, *op, t, d, y, work_a)? {
                return r;
            }
        }
        // HL as the accumulator (ARI chaining on HL)
        if first == Atom::Pair('H') && *d == Atom::Pair('H') {
            return self.hl_chain(x, work_a);
        }
        // three-register forms and accumulator chains through A
        self.a_chain(&first, x, d, y, work_a)
    }

    fn negate(&mut self, s: &Atom, d: &Atom, work_a: bool) -> GResult {
        match (s, d) {
            (_, Atom::R('A')) if r8(s).is_some() => {
                if *s != Atom::R('A') {
                    self.t(&format!("{}:A", s))?;
                }
                self.t("NOT(A):A A+1:A")
            }
            (_, _) if r8(s).is_some() && r8(d).is_some() => {
                if !work_a {
                    return Err(format!("E122 -{}:{} needs <A>.", s, d));
                }
                self.t(&format!("{s}:A NOT(A):A A:{d} {d}+1:{d}"))
            }
            (Atom::Pair(p), Atom::Pair(q)) => {
                if !work_a {
                    return Err(format!("E122 -{}:{} needs <A>.", s, d));
                }
                let (sh, sl) = halves(*p);
                let (dh, dl) = halves(*q);
                let dd = pair_name(*q);
                self.t(&format!("{sh}:A NOT(A):A A:{dh} {sl}:A NOT(A):A A:{dl} {dd}+1:{dd}"))
            }
            _ => Err(format!("E109 -{}:{} is not a valid statement.", s, d)),
        }
    }

    /// r1+n:r2, r+n:rr, rr1+n:rr2, SP+n:SP, HL+n:HL<rr> (ARI-3 to ARI-5, STK-3).
    fn increment(&mut self, s: &Atom, up: bool, n: i64, d: &Atom, y: &Elem) -> Result<Option<GResult>, String> {
        if n < 0 {
            return Ok(None);
        }
        let sign = if up { "+" } else { "-" };
        // 8-bit destination
        if let (Some(_), Some(dr)) = (r8(s), r8(d)) {
            if dr == 6 && *s != Atom::M {
                return Err(format!("E109 {}{}{}:(HL) is not valid; (HL) is a result only when it is also the origin.", s, sign, n).into());
            }
            if s != d {
                self.t(&format!("{}:{}", s, d))?;
            }
            if *d == Atom::R('A') && n != 1 {
                return Ok(Some(self.alu(if up { 0 } else { 2 }, &Atom::Num(n))));
            }
            for _ in 0..n {
                self.b((if up { 0x04 } else { 0x05 }) | (dr << 3));
            }
            return Ok(Some(Ok(())));
        }
        // register pair destination
        if let Some(dp) = rp(d) {
            if r8(s).is_some() {
                if *s == Atom::M {
                    return Ok(None);
                }
                if *d == Atom::SP {
                    return Ok(None);
                }
                self.t(&format!("{}:{}", s, d))?;
            } else if let Some(_) = rp(s) {
                if s != d {
                    if *s == Atom::SP || *d == Atom::SP {
                        return Ok(None);
                    }
                    self.t(&format!("{}:{}", s, d))?;
                } else if *d == Atom::Pair('H') && n >= 4 {
                    // HL+n:HL<rr> (ARI-5)
                    let w = y.work.clone().unwrap_or_default();
                    if let Some(Atom::Pair(p)) = w.iter().find(|a| matches!(a, Atom::Pair('B') | Atom::Pair('D'))) {
                        let pn = pair_name(*p);
                        let v = if up { n } else { -n };
                        return Ok(Some(self.t(&format!("{v}:{pn} HL+{pn}:HL"))));
                    }
                }
            } else {
                return Ok(None);
            }
            for _ in 0..n {
                self.b((if up { 0x03 } else { 0x0B }) | (dp << 4));
            }
            return Ok(Some(Ok(())));
        }
        Ok(None)
    }

    /// Division by a power of two (LOG-5 to LOG-8).
    fn divide(&mut self, s: &Atom, m: i64, d: &Atom, y: &Elem, x: &Elem) -> GResult {
        let k = pow2(m).ok_or_else(|| format!("E104 {} is not a valid divisor (2, 4, ..., 128).", m))?;
        let rar = "FC,A>*1:A,FC";
        let work: Vec<Atom> = y.work.clone().or_else(|| x.work.clone()).unwrap_or_default();
        let has = |r: &str| work.iter().any(|a| a.to_string() == r);
        // A divided in place
        let a_div = |k: u32| -> String {
            if k == 1 {
                format!("0:FC<F> {rar}")
            } else {
                let mut v = vec![rar; k as usize].join(" ");
                v.push_str(&format!(" A**{}:A", 255u32 >> k));
                v
            }
        };
        if r8(s).is_some() {
            if *d == Atom::R('A') {
                if *s != Atom::R('A') {
                    self.t(&format!("{}:A", s))?;
                }
                return self.t(&a_div(k));
            }
            if r8(d).is_some() {
                let body = format!("{}:A {} A:{}", s, a_div(k), d);
                if has("A") {
                    return self.t(&body);
                }
                return self.t(&format!("A:STK {} STK:A", body));
            }
            return Err(format!("E109 {}/{}:{} is not a valid statement.", s, m, d));
        }
        let p = match s {
            Atom::Pair(p) => *p,
            _ => return Err(format!("E109 {}/{}:{} is not a valid statement.", s, m, d)),
        };
        let (h, l) = halves(p);
        let round = |sh: &Atom, sl: &Atom, dh: &Atom, dl: &Atom, clear: bool| -> String {
            let c = if clear { "0:FC<F> " } else { "" };
            format!("{c}{sh}:A {rar} A:{dh} {sl}:A {rar} A:{dl}")
        };
        let last = |sh: &Atom, sl: &Atom| format!("{sh}:A {rar} {sl}:A {rar}");
        match d {
            Atom::R('A') => {
                if k == 1 {
                    return self.t(&last(&h, &l));
                }
                // rr1/m:A<rr2>: the work pair takes the intermediate results
                if let Some(Atom::Pair(q)) = work.iter().find(|a| matches!(a, Atom::Pair(_))) {
                    if *q == p {
                        return Err("E122 the work pair must differ from the dividend".into());
                    }
                    let (wh, wl) = halves(*q);
                    let mut v = vec![round(&h, &l, &wh, &wl, false)];
                    for _ in 1..k - 1 {
                        v.push(round(&wh, &wl, &wh, &wl, false));
                    }
                    v.push(last(&wh, &wl));
                    return self.t(&v.join(" "));
                }
                let pn = pair_name(p);
                let mut v = vec![format!("{pn}:STK")];
                for _ in 0..k - 1 {
                    v.push(round(&h, &l, &h, &l, false));
                }
                v.push(last(&h, &l));
                v.push(format!("STK:{pn}"));
                self.t(&v.join(" "))
            }
            Atom::Pair(q) => {
                let (dh, dl) = halves(*q);
                let mut v = vec![round(&h, &l, &dh, &dl, true)];
                for _ in 1..k {
                    v.push(round(&dh, &dl, &dh, &dl, true));
                }
                let body = v.join(" ");
                if has("A") {
                    self.t(&body)
                } else {
                    self.t(&format!("A:STK {} STK:A", body))
                }
            }
            r if r8(r).is_some() => {
                if !has("A") {
                    return Err(format!("E122 {}/{}:{} needs <A>.", s, m, d));
                }
                if k == 1 {
                    return self.t(&format!("{} A:{}", last(&h, &l), r));
                }
                // rr/m:r1<A,r2>
                let r2 = work.iter().find(|a| a.is_bl() && *a != r).cloned();
                let r2 = match r2 {
                    Some(r2) if r2 != l => r2,
                    _ => return Err(format!("E122 {}/{}:{} needs <A,r> with r not {}.", s, m, d, l)),
                };
                let mut v = vec![round(&h, &l, &r2, r, false)];
                for _ in 1..k - 1 {
                    v.push(round(&r2, r, &r2, r, false));
                }
                v.push(format!("{} A:{}", last(&r2, r), r));
                self.t(&v.join(" "))
            }
            _ => Err(format!("E109 {}/{}:{} is not a valid statement.", s, m, d)),
        }
    }

    /// Register-pair arithmetic: rr1+rr2:rr3, rr1-rr2:rr3, rr1+r:rr2, r+rr1:rr2, r1+r2:rr
    /// (ARI-8 to ARI-11); HL+rr:HL.
    fn pair_arith(&mut self, s: &Atom, op: Op, t: &Term, d: &Atom, _y: &Elem, work_a: bool) -> Result<Option<GResult>, String> {
        if op != Op::Add && op != Op::Sub {
            return Ok(None);
        }
        let o = match t.as_slice() {
            [a] => a.clone(),
            _ => return Ok(None),
        };
        let add = op == Op::Add;
        // HL+rr:HL (DAD); HL+HL:HL is invalid (ARI-2)
        if *s == Atom::Pair('H') && *d == Atom::Pair('H') && add {
            match o {
                Atom::Pair('B') => {
                    self.b(9);
                    return Ok(Some(Ok(())));
                }
                Atom::Pair('D') => {
                    self.b(25);
                    return Ok(Some(Ok(())));
                }
                Atom::SP => {
                    self.b(57);
                    return Ok(Some(Ok(())));
                }
                Atom::Pair('H') => return Err("E109 HL+HL:HL is not valid; write HL*2:HL.".into()),
                _ => {}
            }
        }
        if let (Atom::Pair(p1), Atom::Pair(p2), Atom::Pair(p3)) = (s, &o, d) {
            if add && *p3 != 'B' && p1 != p2 {
                // the twelve efficient forms (p. 50)
                let other = |a: char, b: char| if a == 'H' { b } else { a };
                if *p3 == 'H' {
                    if *p1 == 'H' || *p2 == 'H' {
                        let q = other(*p1, *p2);
                        return Ok(Some(self.t(&format!("HL+{}:HL", pair_name(q)))));
                    }
                    // BC+DE:HL = B:H C:L HL+DE:HL; DE+BC:HL = D:H E:L HL+BC:HL
                    let (h1, l1) = halves(*p1);
                    return Ok(Some(self.t(&format!("{h1}:H {l1}:L HL+{}:HL", pair_name(*p2)))));
                }
                // destination DE
                if *p1 == 'H' || *p2 == 'H' {
                    let q = other(*p1, *p2);
                    if q == 'D' {
                        return Ok(Some(self.t("DE:HL/HL:DE HL+DE:HL DE:HL/HL:DE")));
                    }
                    return Ok(Some(self.t("H:D L:E HL+BC:HL DE:HL/HL:DE")));
                }
                // BC+DE:DE, DE+BC:DE
                return Ok(Some(self.t("DE:HL/HL:DE HL+BC:HL DE:HL/HL:DE")));
            }
            // byte-wise: rr1+rr2:rr3<A>, rr1-rr2:rr3<A>
            let (h1, l1) = halves(*p1);
            let (h2, l2) = halves(*p2);
            let (h3, l3) = halves(*p3);
            let (o1, o2) = if add { ("+", "+FC+") } else { ("-", "-FC-") };
            let body = format!("{l1}:A A{o1}{l2}:A A:{l3} {h1}:A A{o2}{h2}:A A:{h3}");
            if work_a {
                return Ok(Some(self.t(&body)));
            }
            if *p3 == 'B' {
                return Err(format!("E122 {}{}{}:BC needs <A>.", s, op.text(), o).into());
            }
            return Ok(Some(self.t(&format!("A:STK {} STK:A", body))));
        }
        // rr1+r:rr2, r+rr1:rr2, rr1-r:rr2 (r = A..L, (HL))
        let (pp, r) = match (s, &o) {
            (Atom::Pair(p), r) if r8(r).is_some() => (*p, r.clone()),
            (r, Atom::Pair(p)) if r8(r).is_some() && add => (*p, r.clone()),
            _ => {
                // r1+r2:rr<A> and r1-r2:rr<A>
                if let (Some(_), Some(_), Atom::Pair(q)) = (r8(s), r8(&o), d) {
                    if !work_a {
                        return Err(format!("E122 {}{}{}:{} needs <A>.", s, op.text(), o, pair_name(*q)));
                    }
                    let (h, l) = halves(*q);
                    let load = if *s == Atom::R('A') { String::new() } else { format!("{}:A ", s) };
                    return Ok(Some(self.t(&format!("{load}A{}{}:A A:{l} 0:A A+FC+0:A A:{h}", op.text(), o))));
                }
                return Ok(None);
            }
        };
        let q = match d {
            Atom::Pair(q) => *q,
            _ => return Ok(None),
        };
        let (h1, l1) = halves(pp);
        let (h2, l2) = halves(q);
        let load = if r == Atom::R('A') { String::new() } else { format!("{}:A ", r) };
        let body = if add {
            format!("{load}A+{l1}:A A:{l2} {h1}:A A+FC+0:A A:{h2}")
        } else {
            let dn = pair_name(q);
            format!("{load}NOT(A):A A+{l1}:A A:{l2} {h1}:A A+FC+255:A A:{h2} {dn}+1:{dn}")
        };
        if work_a {
            Ok(Some(self.t(&body)))
        } else {
            Ok(Some(self.t(&format!("A:STK {} STK:A", body))))
        }
    }

    /// A chain of operations on HL (ARI chaining, p. 50).
    fn hl_chain(&mut self, x: &Elem, work_a: bool) -> GResult {
        let save = |inner: String| if work_a { inner } else { format!("A:STK {} STK:A", inner) };
        for (op, t) in &x.ops {
            let a = match t.as_slice() {
                [a] => a.clone(),
                _ => return Err(format!("E109 {}:HL is not a valid statement.", x)),
            };
            match (op, &a) {
                (Op::Add, Atom::Num(n)) if *n >= 0 => {
                    for _ in 0..*n {
                        self.b(35);
                    }
                }
                (Op::Sub, Atom::Num(n)) if *n >= 0 => {
                    for _ in 0..*n {
                        self.b(43);
                    }
                }
                (Op::Mul, Atom::Num(n)) => {
                    let k = pow2(*n).ok_or("E104 the multiplier must be 2, 4, ..., 128")?;
                    for _ in 0..k {
                        self.b(41);
                    }
                }
                (Op::Add, Atom::Pair('B')) => self.b(9),
                (Op::Add, Atom::Pair('D')) => self.b(25),
                (Op::Add, Atom::SP) => self.b(57),
                (Op::Add, Atom::Pair('H')) => return Err("E109 HL+HL:HL is not valid; write HL*2:HL.".into()),
                (Op::Add, Atom::R('A')) => self.t(&save("A+L:A A:L FC? (H+1:H)".into()))?,
                (Op::Sub, Atom::R('A')) => self.t(&save("NOT(A):A A+L:A A:L FNC? (H-1:H) HL+1:HL".into()))?,
                (Op::Sub, Atom::Pair(p)) if *p != 'H' => {
                    let (h, l) = halves(*p);
                    self.t(&save(format!("L:A A-{l}:A A:L H:A A-FC-{h}:A A:H")))?
                }
                (Op::Div, Atom::Num(n)) => {
                    let k = pow2(*n).ok_or("E104 the divisor must be 2, 4, ..., 128")?;
                    let mut v = Vec::new();
                    for _ in 0..k {
                        v.push("0:FC<F> H:A FC,A>*1:A,FC A:H L:A FC,A>*1:A,FC A:L".to_string());
                    }
                    self.t(&save(v.join(" ")))?
                }
                _ => return Err(format!("E109 {}:HL is not a valid statement.", x)),
            }
        }
        Ok(())
    }

    /// Operations chained in A, with the result stored to `d` (LOG-9, ARI-8, ARI-12).
    fn a_chain(&mut self, first: &Atom, x: &Elem, d: &Atom, y: &Elem, work_a: bool) -> GResult {
        let a = Atom::R('A');
        if *d != a && !work_a {
            return Err(format!("E109 {}:{} is not a valid statement (a work register <A> may be needed).", x, y));
        }
        if *d != a && r8(d).is_none() {
            return Err(format!("E109 {}:{} is not a valid statement.", x, y));
        }
        if *first != a {
            if r8(first).is_none() && imm_val(&Elem::atom(first.clone())).is_none() {
                return Err(format!("E109 {}:{} is not a valid statement.", x, y));
            }
            self.t(&format!("{}:A", first))?;
        }
        for (op, t) in &x.ops {
            let o = match t.as_slice() {
                [o] => o.clone(),
                _ => return Err(format!("E109 {}:{} is not a valid statement.", x, y)),
            };
            match op {
                Op::Add | Op::Sub => {
                    if o == a && *op == Op::Add {
                        return Err("E109 A+A:A is not valid; write A*2:A.".into());
                    }
                    if o == Atom::Num(1) {
                        self.b(if *op == Op::Add { 60 } else { 61 });
                    } else {
                        self.alu(if *op == Op::Add { 0 } else { 2 }, &o)?;
                    }
                }
                Op::And => self.alu(4, &o)?,
                Op::Xor => self.alu(5, &o)?,
                Op::Or => self.alu(6, &o)?,
                Op::Shl | Op::Shr => {
                    let n = match o {
                        Atom::Num(n) if (1..=7).contains(&n) => n,
                        _ => return Err("E104 a shift count is 1 to 7".into()),
                    };
                    for _ in 0..n {
                        self.b(if *op == Op::Shl { 7 } else { 15 });
                    }
                }
                Op::Mul => {
                    let k = match o {
                        Atom::Num(n) => pow2(n).ok_or("E104 the multiplier must be 2, 4, ..., 128")?,
                        _ => return Err("E104 the multiplier must be a number".into()),
                    };
                    for _ in 0..k {
                        self.b(135);
                    }
                }
                Op::Div => {
                    let m = match o {
                        Atom::Num(n) => n,
                        _ => return Err("E104 the divisor must be a number".into()),
                    };
                    self.divide(&a, m, &a, &Elem::atom(a.clone()), &Elem::atom(a.clone()))?;
                }
            }
        }
        if *d != a {
            self.t(&format!("A:{}", d))?;
        }
        Ok(())
    }
}

/// The value of one element of a two-byte list m,n or P(l1,l2).
fn list_byte(a: &Atom) -> Result<Val, String> {
    match a {
        Atom::Num(n) => Ok(Val::num(*n)),
        Atom::Ptr { vals, base: None, neg: false } if vals.len() == 1 => Ok(vals[0].clone()),
        _ => Err(format!("E104 {} is not a valid operand.", a)),
    }
}

/// An offset as an 8-bit immediate in MOL text: a number, or P(label).
fn imm_text(v: &Val) -> String {
    match v.as_num() {
        Some(n) => n.to_string(),
        None => format!("P({})", MemText(v)),
    }
}

/// A value as a 16-bit immediate in MOL text.
fn word_imm_text(v: &Val) -> String {
    imm_text(v)
}

struct MemText<'a>(&'a Val);
impl std::fmt::Display for MemText<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // reuse Atom::Mem's rendering
        write!(f, "{}", Atom::Mem(self.0.clone()))
    }
}

enum Plan {
    One(String, Cond),
    All(Vec<(String, Cond)>),
    Any(Vec<(String, Cond)>),
}

/// How a comparison is compiled (FLW-7 to FLW-13).
fn cmp_plan(lhs: &Atom, op: CmpOp, rhs: &Atom, work: Option<&[Atom]>) -> Result<Plan, String> {
    let work_a = work.map_or(false, |w| w.iter().any(|a| *a == Atom::R('A')));
    let a = Atom::R('A');
    use CmpOp::*;
    // A against a number
    let a_num = |n: i64| -> Plan {
        match (op, n) {
            (Eq, 0) => Plan::One("0:FC<F>".into(), Cond::Z),
            (Ne, 0) | (Gt, 0) => Plan::One("0:FC<F>".into(), Cond::NZ),
            (Lt, 0) => Plan::One("A<=>0".into(), Cond::C),
            (Ge, 0) => Plan::One("A<=>0".into(), Cond::NC),
            (Le, 0) => Plan::One("A<=>1".into(), Cond::C),
            (Lt, 128) => Plan::One("0:FC<F>".into(), Cond::P),
            (Ge, 128) => Plan::One("0:FC<F>".into(), Cond::M),
            // 256 and 257 are printed as one-byte operands (p. 57); only the low 8 bits fit
            (Eq, n) => Plan::One(format!("A<=>{}", n & 255), Cond::Z),
            (Ne, n) => Plan::One(format!("A<=>{}", n & 255), Cond::NZ),
            (Lt, n) => Plan::One(format!("A<=>{}", n & 255), Cond::C),
            (Ge, n) => Plan::One(format!("A<=>{}", n & 255), Cond::NC),
            (Gt, n) => Plan::One(format!("A<=>{}", (n + 1) & 255), Cond::NC),
            (Le, n) => Plan::One(format!("A<=>{}", (n + 1) & 255), Cond::C),
        }
    };
    let num = |r: &Atom| match r {
        Atom::Num(n) => Some(*n),
        _ => None,
    };
    if *lhs == a {
        if let Some(n) = num(rhs) {
            return Ok(a_num(n));
        }
        if let Atom::Ptr { .. } = rhs {
            let c = match op {
                Eq => Cond::Z,
                Ne => Cond::NZ,
                Lt => Cond::C,
                Ge => Cond::NC,
                _ => return Err("E116 > and <= with a pointer operand are not valid comparisons.".into()),
            };
            return Ok(Plan::One(format!("A<=>{}", rhs), c));
        }
        if r8(rhs).is_some() {
            let s = format!("A<=>{}", rhs);
            return Ok(match op {
                Eq => Plan::One(s, Cond::Z),
                Ne => Plan::One(s, Cond::NZ),
                Lt => Plan::One(s, Cond::C),
                Ge => Plan::One(s, Cond::NC),
                // C and Z both tested (p. 56)
                Gt => Plan::All(vec![(s, Cond::NC), (String::new(), Cond::NZ)]),
                Le => Plan::Any(vec![(s, Cond::C), (String::new(), Cond::Z)]),
            });
        }
        return Err(format!("E116 A{}{} is not a valid comparison.", op.text(), rhs));
    }
    // registers and (HL) against zero without a work register: increment and decrement
    if r8(lhs).is_some() && num(rhs) == Some(0) && !work_a && matches!(op, Eq | Ne) {
        let c = if op == Eq { Cond::Z } else { Cond::NZ };
        return Ok(Plan::One(format!("{lhs}+1:{lhs} {lhs}-1:{lhs}"), c));
    }
    // single registers with <A>: one of them goes to A
    if r8(lhs).is_some() {
        if !work_a {
            return Err(format!("E116 {}{}{} is not a valid comparison (<A> is needed).", lhs, op.text(), rhs));
        }
        if let Some(n) = num(rhs) {
            let p = a_num(n);
            return Ok(match p {
                Plan::One(s, c) => Plan::One(format!("{}:A {}", lhs, s), c),
                p => p,
            });
        }
        if r8(rhs).is_some() {
            return Ok(match op {
                Eq => Plan::One(format!("{lhs}:A A<=>{rhs}"), Cond::Z),
                Ne => Plan::One(format!("{lhs}:A A<=>{rhs}"), Cond::NZ),
                Lt => Plan::One(format!("{lhs}:A A<=>{rhs}"), Cond::C),
                Ge => Plan::One(format!("{lhs}:A A<=>{rhs}"), Cond::NC),
                Gt => Plan::One(format!("{rhs}:A A<=>{lhs}"), Cond::C),
                Le => Plan::One(format!("{rhs}:A A<=>{lhs}"), Cond::NC),
            });
        }
        return Err(format!("E116 {}{}{} is not a valid comparison.", lhs, op.text(), rhs));
    }
    // register pairs with <A>
    if let Atom::Pair(p) = lhs {
        if !work_a {
            return Err(format!("E116 {}{}{} is not a valid comparison (<A> is needed).", lhs, op.text(), rhs));
        }
        let (h1, l1) = halves(*p);
        if num(rhs) == Some(0) && matches!(op, Eq | Ne) {
            let c = if op == Eq { Cond::Z } else { Cond::NZ };
            return Ok(Plan::One(format!("{h1}:A A+*{l1}:A"), c));
        }
        let (h2, l2): (String, String) = match rhs {
            Atom::Pair(q) => {
                let (h, l) = halves(*q);
                (h.to_string(), l.to_string())
            }
            Atom::Num(n) => (((n >> 8) & 255).to_string(), (n & 255).to_string()),
            _ => return Err(format!("E116 {}{}{} is not a valid comparison.", lhs, op.text(), rhs)),
        };
        let sub = |ah: &str, al: &str, bh: &str, bl: &str| format!("{al}:A A-{bl}:A {ah}:A A-FC-{bh}:A");
        let (h1, l1) = (h1.to_string(), l1.to_string());
        let rhs_is_pair = matches!(rhs, Atom::Pair(_));
        return Ok(match op {
            Eq => Plan::All(vec![(format!("{h1}:A A<=>{h2}"), Cond::Z), (format!("{l1}:A A<=>{l2}"), Cond::Z)]),
            Ne => Plan::Any(vec![(format!("{h1}:A A<=>{h2}"), Cond::NZ), (format!("{l1}:A A<=>{l2}"), Cond::NZ)]),
            Lt => Plan::One(sub(&h1, &l1, &h2, &l2), Cond::C),
            Ge => Plan::One(sub(&h1, &l1, &h2, &l2), Cond::NC),
            Gt if rhs_is_pair => Plan::One(sub(&h2, &l2, &h1, &l1), Cond::C),
            Le if rhs_is_pair => Plan::One(sub(&h2, &l2, &h1, &l1), Cond::NC),
            _ => return Err(format!("E116 {}{}{} is not a valid comparison.", lhs, op.text(), rhs)),
        });
    }
    Err(format!("E116 {}{}{} is not a valid comparison.", lhs, op.text(), rhs))
}

// ---------------------------------------------------------------------------------------
// Parsed statement structure and the same-line compound transformations
// ---------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub enum PStmt {
    S(Stmt),
    Cond(Test, Box<PStmt>),
    Group(Vec<PStmt>),
}

pub fn parse_piece(p: &Piece) -> Result<PStmt, String> {
    Ok(match p {
        Piece::Simple(t) => PStmt::S(parse_stmt(t)?),
        Piece::Cond(test, body) => {
            let t = match flag_test(test) {
                Some(t) => t,
                None => cmp_test(test)?,
            };
            PStmt::Cond(t, Box::new(parse_piece(body)?))
        }
        Piece::Group(v) => {
            let mut out = Vec::new();
            for x in v {
                out.push(parse_piece(x)?);
            }
            PStmt::Group(out)
        }
    })
}

/// If the statement is r+1:r or r-1:r (r a register or (HL)), the register (FLW-14).
fn inc_dec_target(p: &PStmt) -> Option<Atom> {
    if let PStmt::S(Stmt::Chain(es)) = p {
        if es.len() == 2 {
            let (x, y) = (&es[0], &es[1]);
            if let (Some(d), false) = (y.single(), x.neg) {
                if x.first.len() == 1 && x.first[0] == *d && x.ops.len() == 1 && r8(d).is_some() {
                    let (op, t) = &x.ops[0];
                    if (*op == Op::Add || *op == Op::Sub) && is_num(t, 1) {
                        return Some(d.clone());
                    }
                }
            }
        }
    }
    None
}

/// WM-6 to WM-8: an indirect word load or store followed on the same line by an increment
/// of its index register is compiled with the index register as a work register.
fn compound_word_increment(v: &mut Vec<PStmt>) {
    let mut i = 0;
    while i + 1 < v.len() {
        let pair = match (&v[i], &v[i + 1]) {
            (PStmt::S(Stmt::Chain(a)), PStmt::S(Stmt::Chain(b))) => Some((a.clone(), b.clone())),
            _ => None,
        };
        if let Some((a, b)) = pair {
            // the load or store may end a chain: A:BC:(HL) HL+2:HL (p. 34)
            let k = a.len();
            if k >= 2 && b.len() == 2 {
                let src = if k == 2 { a[0].clone() } else { a[k - 2].bare() };
                let found = word_index_reg(&src, &a[k - 1])
                    // not when the index register is already a work register
                    .filter(|(ix, _)| !src.uses(pair_name(*ix)) && !a[k - 1].uses(pair_name(*ix)));
                if let Some((ix, extra)) = found {
                    // b must be ix+n:ix with n > 0
                    let (bx, by) = (&b[0], &b[1]);
                    let ixa = Atom::Pair(ix);
                    if by.single() == Some(&ixa) && !bx.neg && bx.first == [ixa.clone()] && bx.ops.len() == 1 {
                        if let (Op::Add, Some(n)) = (bx.ops[0].0, term_num(&bx.ops[0].1)) {
                            if n > 0 {
                                let mut na = a.clone();
                                let mut w = na[k - 1].work.clone().unwrap_or_default();
                                if k == 2 {
                                    if let Some(x) = na[0].work.take() {
                                        w.extend(x);
                                    }
                                }
                                for r in extra {
                                    if !w.iter().any(|x| x.to_string() == r.to_string()) {
                                        w.push(r);
                                    }
                                }
                                na[k - 1].work = Some(w);
                                v[i] = PStmt::S(Stmt::Chain(na));
                                if n == 1 {
                                    v.remove(i + 1);
                                } else {
                                    let mut nb = b.clone();
                                    nb[0].ops[0].1 = vec![Atom::Num(n - 1)];
                                    v[i + 1] = PStmt::S(Stmt::Chain(nb));
                                }
                            }
                        }
                    }
                }
            }
        }
        i += 1;
    }
}

/// For an indirect word load/store x:y, the index pair and the work registers to add.
fn word_index_reg(x: &Elem, y: &Elem) -> Option<(char, Vec<Atom>)> {
    let (s, d) = (x.first.first()?, y.single()?);
    if !x.ops.is_empty() || x.first.len() != 1 {
        return None;
    }
    let has_a = x.uses("A") || y.uses("A");
    match (s, d) {
        (Atom::M, Atom::Pair(p)) if *p != 'H' => Some(('H', vec![Atom::Pair('H')])),
        (Atom::Ind(i), Atom::Pair(p)) if i != p && has_a => Some((*i, vec![Atom::R('A'), Atom::Pair(*i)])),
        (Atom::Pair('H'), Atom::M) if has_a => Some(('H', vec![Atom::R('A'), Atom::Pair('H')])),
        (Atom::Pair(_), Atom::M) => Some(('H', vec![Atom::Pair('H')])),
        (Atom::Pair(_), Atom::Ind(i)) if has_a => Some((*i, vec![Atom::R('A'), Atom::Pair(*i)])),
        _ => None,
    }
}
