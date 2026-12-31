//! Compiling one module: the line loop, labels, locations, data definitions, entry points,
//! error messages and the listing (manual pp. 7-23, 68-70).

use crate::gen::{parse_piece, Emit, Gen, PStmt};
use crate::source::*;
use crate::syntax::*;
use std::collections::{BTreeMap, HashMap};

/// A message of the compilation (the manual's E-numbers where one applies).
#[derive(Debug, Clone, PartialEq)]
pub struct Msg {
    pub code: Option<u16>,
    pub warning: bool,
    /// Line in the source file (1-based); 0 when not tied to a line.
    pub line: usize,
    /// Listing line number (the compiler's numbering of code lines).
    pub listing_line: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LocKind {
    Main,
    Work,
    Named(String),
    /// LOCATION('DUMMY'): offsets only, never allocated (p. 36).
    Dummy,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LocDef {
    pub kind: LocKind,
    pub size: u32,
    pub align: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fixup {
    /// Offset in the main location.
    pub at: u32,
    /// 1 or 2 bytes.
    pub width: u8,
    pub val: Val,
    pub line: usize,
}

/// The result of compiling a module: the relocatable object.
#[derive(Debug, Clone, Default)]
pub struct Module {
    pub file: String,
    pub title: String,
    /// Contents of the main location (location 0).
    pub code: Vec<u8>,
    pub fixups: Vec<Fixup>,
    pub locations: Vec<LocDef>,
    /// label -> (location number, offset)
    pub labels: BTreeMap<String, (usize, u32)>,
    /// ENTRY('name') -> offset in the main location
    pub entries: Vec<(String, u32)>,
    /// ENTRY(n) -> offset in the main location
    pub interrupts: Vec<(u8, u32)>,
    pub msgs: Vec<Msg>,
    pub listing: Vec<ListLine>,
}

#[derive(Debug, Clone, Default)]
pub struct ListLine {
    pub number: Option<usize>,
    pub loc: usize,
    pub offset: u32,
    pub bytes: Vec<u8>,
    pub text: String,
    pub stack: Option<i64>,
    pub msgs: Vec<String>,
    /// The line has a data statement (B, W, P, BP): its bytes are not instructions.
    pub data: bool,
}

impl Module {
    pub fn has_errors(&self) -> bool {
        self.msgs.iter().any(|m| !m.warning)
    }
}

impl Default for LocKind {
    fn default() -> Self {
        LocKind::Main
    }
}

/// Settings of a compilation.
#[derive(Debug, Clone)]
pub struct Options {
    pub conditions: HashMap<String, i64>,
    pub library: Library,
}

impl Default for Options {
    fn default() -> Self {
        Options { conditions: default_conditions(), library: Library::default() }
    }
}

struct State<'a> {
    m: Module,
    opts: &'a Options,
    equates: Equates,
    cur_loc: usize,
    /// sizes of all locations, index = location number
    loc_size: Vec<u32>,
    pending_labels: Vec<String>,
    next_label: u32,
    listing_no: usize,
    code_seen: bool,
    ended: bool,
    opt_errors: bool,
    opt_stack: bool,
    stack_depth: i64,
    work_defined: bool,
    named_locs: Vec<String>,
    line_has_data: bool,
}

/// Compile one module from its source text.
pub fn compile(file: &str, src: &str, opts: &Options) -> Module {
    let mut st = State {
        m: Module {
            file: file.to_string(),
            title: "UNNAMED ROUTINE".into(),
            locations: vec![LocDef { kind: LocKind::Main, size: 0, align: 1 }],
            ..Default::default()
        },
        opts,
        equates: Equates::new(),
        cur_loc: 0,
        loc_size: vec![0],
        pending_labels: Vec::new(),
        next_label: 0,
        listing_no: 0,
        code_seen: false,
        ended: false,
        opt_errors: false,
        opt_stack: false,
        stack_depth: 0,
        work_defined: false,
        named_locs: Vec::new(),
        line_has_data: false,
    };
    // the line queue: (source line number, text); FILE statements push library lines
    let mut queue: Vec<(usize, String)> = src.lines().enumerate().map(|(i, l)| (i + 1, l.to_string())).collect();
    queue.reverse();
    let mut skipping = false;
    while let Some((no, text)) = queue.pop() {
        if st.ended {
            break; // source after END is ignored
        }
        let raw = split_line(&text);
        // conditional compilation (DIR-29)
        if let RawLine::Cond(c) = &raw {
            let t = c.trim_end();
            if t == "." {
                skipping = false;
            } else {
                match eval_condition(t, &opts.conditions) {
                    Ok(v) => skipping = v == 0,
                    Err(e) => st.error(no, None, e),
                }
            }
            st.list_plain(&text);
            continue;
        }
        if skipping {
            continue;
        }
        match raw {
            RawLine::Blank => continue,
            RawLine::Comment => st.list_plain(&text),
            RawLine::Eject { printed } => {
                if printed {
                    st.list_plain(&text);
                }
            }
            RawLine::Cond(_) => unreachable!(),
            RawLine::Code(cl) => {
                if let Some(lines) = st.code_line(no, &text, cl) {
                    // the library lines are read next, in order
                    for l in lines.into_iter().rev() {
                        queue.push((no, l));
                    }
                }
            }
        }
    }
    if !st.ended {
        st.error(0, Some(115), "E115 No END statement was found in the program. A dummy END statement has been inserted.".into());
    }
    st.finish()
}

impl<'a> State<'a> {
    fn error(&mut self, line: usize, code: Option<u16>, text: String) {
        self.m.msgs.push(Msg { code, warning: false, line, listing_line: self.listing_no, text });
    }
    fn warning(&mut self, line: usize, code: Option<u16>, text: String) {
        self.m.msgs.push(Msg { code, warning: true, line, listing_line: self.listing_no, text });
    }
    fn list_plain(&mut self, text: &str) {
        self.m.listing.push(ListLine { text: text.to_string(), loc: self.cur_loc, offset: self.loc_size[self.cur_loc], ..Default::default() });
    }

    /// Compile a code line. Returns library lines to insert (FILE statement).
    fn code_line(&mut self, no: usize, text: &str, cl: CodeLine) -> Option<Vec<String>> {
        self.listing_no += 1;
        self.line_has_data = false;
        let mut line_msgs: Vec<(Option<u16>, String)> = Vec::new();
        let start_loc = self.cur_loc;
        let start_off = self.loc_size[self.cur_loc];
        let start_code = self.m.code.len();
        let mut line_error = false;
        for (code, t) in &cl.errors {
            line_msgs.push((Some(*code), t.clone()));
            if *code != 105 {
                line_error = true;
            }
        }
        if let Some(l) = &cl.label {
            if valid_label(l) {
                self.pending_labels.push(l.clone());
            }
        }
        let mut insert = None;
        let (field, subst_errs) = self.equates.substitute(&cl.stmts);
        for e in subst_errs {
            line_msgs.push((Some(102), e));
        }
        let trimmed = field.trim();
        if !trimmed.is_empty() {
            if let Some((sym, val)) = equate(&cl.stmts) {
                // the right-hand side is substituted at definition time
                let (v, errs) = self.equates.substitute(&val);
                for e in errs {
                    line_msgs.push((Some(102), e));
                }
                self.equates.define(&sym, Equates::normalize_value(&v));
            } else {
                match self.statements(no, trimmed) {
                    Ok(Some(lines)) => insert = Some(lines),
                    Ok(None) => {}
                    Err(es) => {
                        for e in es {
                            line_error = true;
                            line_msgs.push((code_of(&e), e));
                        }
                    }
                }
            }
        }
        // errors in the main location insert three PAUSE statements (DIR-31)
        if line_error && self.cur_loc == 0 && !self.ended {
            self.emit_bytes(&[0, 0, 0]);
        }
        let bytes = if self.cur_loc == 0 && start_loc == 0 { self.m.code[start_code..].to_vec() } else { Vec::new() };
        let mut ll = ListLine {
            number: Some(self.listing_no),
            loc: start_loc,
            offset: start_off,
            bytes,
            text: text.to_string(),
            stack: if self.opt_stack { Some(self.stack_depth) } else { None },
            msgs: Vec::new(),
            data: self.line_has_data || line_error,
        };
        for (code, t) in line_msgs {
            let warning = code == Some(114);
            if self.opt_errors {
                ll.msgs.push(t.clone());
            }
            self.m.msgs.push(Msg { code, warning, line: no, listing_line: self.listing_no, text: t });
        }
        self.m.listing.push(ll);
        insert
    }

    /// The statements of a line.
    fn statements(&mut self, no: usize, field: &str) -> Result<Option<Vec<String>>, Vec<String>> {
        let words = split_words(field).map_err(|e| vec![e])?;
        let pieces = structure(&words).map_err(|e| vec![e])?;
        let mut errs = Vec::new();
        let mut run: Vec<Piece> = Vec::new();
        let mut insert = None;
        for p in pieces {
            // directives are handled here; runs of executable statements go to the generator
            let parsed = match parse_piece(&p) {
                Ok(x) => x,
                Err(e) => {
                    self.flush(no, &mut run, &mut errs);
                    errs.push(e);
                    continue;
                }
            };
            if let PStmt::S(s) = &parsed {
                if is_directive(s) {
                    self.flush(no, &mut run, &mut errs);
                    match self.directive(no, s) {
                        Ok(Some(lines)) => insert = Some(lines),
                        Ok(None) => {}
                        Err(e) => errs.push(e),
                    }
                    continue;
                }
            }
            run.push(p);
        }
        self.flush(no, &mut run, &mut errs);
        if errs.is_empty() {
            Ok(insert)
        } else {
            Err(errs)
        }
    }

    fn flush(&mut self, _no: usize, run: &mut Vec<Piece>, errs: &mut Vec<String>) {
        if run.is_empty() {
            return;
        }
        let pieces = std::mem::take(run);
        let mut g = Gen::new(&mut self.next_label);
        let r = g.pieces(&pieces);
        let out = std::mem::take(&mut g.out);
        let stack = g.stack;
        match r {
            Ok(()) => {
                if self.cur_loc != 0 {
                    errs.push("E118 Constants can be used only in the main location. The constants have been discarded.".into());
                    return;
                }
                self.stack_depth += stack;
                self.code_seen = true;
                self.emit(out);
            }
            Err(e) => errs.push(e),
        }
    }

    fn define_pending(&mut self) {
        let loc = self.cur_loc;
        let off = self.loc_size[loc];
        for l in std::mem::take(&mut self.pending_labels) {
            self.define_label(&l, loc, off);
        }
    }

    fn define_label(&mut self, l: &str, loc: usize, off: u32) {
        if self.m.labels.contains_key(l) {
            self.error(0, Some(107), format!("E107 The label {} has already been defined. This attempted definition has been ignored.", l));
            return;
        }
        self.m.labels.insert(l.to_string(), (loc, off));
    }

    fn emit(&mut self, out: Vec<Emit>) {
        let has_code = out.iter().any(|e| !matches!(e, Emit::Label(_)));
        if has_code {
            self.define_pending();
        }
        for e in out {
            let at = self.m.code.len() as u32;
            match e {
                Emit::Byte(b) => self.m.code.push(b),
                Emit::Val8(v) => {
                    self.m.fixups.push(Fixup { at, width: 1, val: v, line: self.listing_no });
                    self.m.code.push(0);
                }
                Emit::Val16(v) => {
                    self.m.fixups.push(Fixup { at, width: 2, val: v, line: self.listing_no });
                    self.m.code.push(0);
                    self.m.code.push(0);
                }
                Emit::Label(l) => self.define_label(&l, 0, at),
            }
        }
        self.loc_size[0] = self.m.code.len() as u32;
    }

    fn emit_bytes(&mut self, b: &[u8]) {
        self.emit(b.iter().map(|&x| Emit::Byte(x)).collect());
    }

    /// Allocate storage in the current (non-main) location.
    fn allocate(&mut self, n: u32) {
        self.define_pending();
        self.loc_size[self.cur_loc] += n;
    }

    fn directive(&mut self, no: usize, s: &Stmt) -> Result<Option<Vec<String>>, String> {
        match s {
            Stmt::Title(t) => {
                if self.code_seen || self.cur_loc != 0 {
                    return Err("E121 The TITLE statement is incorrectly placed. The statement has been ignored.".into());
                }
                self.m.title = t.clone();
            }
            Stmt::Options(v) => {
                for k in v {
                    match k.as_str() {
                        "ERRORS" => self.opt_errors = true,
                        "NOERRORS" => self.opt_errors = false,
                        "STACK" => self.opt_stack = true,
                        "NOSTACK" => self.opt_stack = false,
                        "TRACE" | "NOTRACE" => {}
                        "DEBUG" | "DISASSEMBLE" | "LIST" | "RECORD" | "ETRACE" | "GTRACE" | "NODEBUG"
                        | "NODISASSEMBLE" | "NOLIST" | "NORECORD" | "NOETRACE" | "NOGTRACE" => {
                            self.warning(no, None, format!("OPTION {} is only in the developmental templates; ignored.", k));
                        }
                        _ => return Err(format!("E104 {} is not a valid operand.", k)),
                    }
                }
            }
            Stmt::EntryExt(name) => {
                if self.cur_loc != 0 {
                    return Err("an entry point must be in the main location".into());
                }
                let off = self.m.code.len() as u32;
                self.m.entries.push((name.clone(), off));
            }
            Stmt::EntryInt(n) => {
                if !(0..=7).contains(n) {
                    return Err(format!("E104 {} is not a valid operand (interrupt slots are 0 to 7).", n));
                }
                let off = self.m.code.len() as u32;
                self.m.interrupts.push((*n as u8, off));
            }
            Stmt::EntryInternal => {
                if self.pending_labels.is_empty() {
                    return Err("label ENTRY needs a label".into());
                }
                // the label is defined at the next statement that generates code
            }
            Stmt::Location { name, align } => {
                let kind = match name {
                    LocName::Work => {
                        if self.work_defined {
                            return Err("E117 Location WORK has already been used in this program. The statement has been ignored.".into());
                        }
                        self.work_defined = true;
                        LocKind::Work
                    }
                    LocName::Named(n) if n == "DUMMY" => LocKind::Dummy,
                    LocName::Named(n) => {
                        if self.named_locs.contains(n) {
                            return Err(format!("E117 Location {} has already been used in this program. The statement has been ignored.", n));
                        }
                        self.named_locs.push(n.clone());
                        LocKind::Named(n.clone())
                    }
                };
                self.define_pending_error();
                self.m.locations.push(LocDef { kind, size: 0, align: (*align).max(1) as u32 });
                self.loc_size.push(0);
                self.cur_loc = self.m.locations.len() - 1;
            }
            Stmt::File(name) => {
                let key = name.clone();
                match self.opts.library.files.get(&key) {
                    Some(lines) => return Ok(Some(lines.clone())),
                    None => return Err(format!("E120 File {} is not in the library.", name)),
                }
            }
            Stmt::End => {
                self.ended = true;
            }
            Stmt::Data { kind, len, list } => {
                self.line_has_data = true;
                self.data(*kind, *len, list.as_ref())?
            }
            _ => unreachable!(),
        }
        Ok(None)
    }

    fn define_pending_error(&mut self) {
        // a label pending at a LOCATION statement applies to nothing in its location
        if !self.pending_labels.is_empty() {
            let ls = std::mem::take(&mut self.pending_labels);
            let loc = self.cur_loc;
            let off = self.loc_size[loc];
            for l in ls {
                self.define_label(&l, loc, off);
            }
        }
    }

    /// B, W, P, BP statements (DIR-17 to DIR-22).
    fn data(&mut self, kind: DataKind, len: Option<i64>, list: Option<&Vec<DataEl>>) -> Result<(), String> {
        let unit: u32 = match kind {
            DataKind::B | DataKind::BP => 1,
            _ => 2,
        };
        if self.cur_loc != 0 {
            if list.is_some() {
                self.allocate(len.unwrap_or(1).max(0) as u32 * unit);
                return Err("E118 Constants can be used only in the main location. The constants have been discarded.".into());
            }
            self.allocate(len.unwrap_or(1).max(0) as u32 * unit);
            return Ok(());
        }
        // main location: the contents must be given
        let mut out: Vec<Emit> = Vec::new();
        let mut err = None;
        match list {
            None => {
                let n = len.unwrap_or(1).max(0) as usize;
                out.extend(std::iter::repeat(Emit::Byte(0)).take(n * unit as usize));
                if n > 0 {
                    err = Some("E119 The contents of data areas in the main location must be specified. Values of zero have been inserted.".to_string());
                }
            }
            Some(l) => {
                let mut items: Vec<Emit> = Vec::new();
                for el in l {
                    match (kind, el) {
                        (DataKind::B, DataEl::Val(v)) => items.push(Emit::Byte((v.k & 255) as u8)),
                        (DataKind::B, DataEl::Str(s)) => items.extend(s.iter().map(|&b| Emit::Byte(b))),
                        (DataKind::W, DataEl::Val(v)) => {
                            let k = v.k & 0xFFFF;
                            items.push(Emit::Byte(k as u8));
                            items.push(Emit::Byte((k >> 8) as u8));
                        }
                        (DataKind::W, DataEl::Str(s)) => {
                            // each pair of characters is one word, the first character in the
                            // high byte (as 'xy':DE, LS-5)
                            for ch in s.chunks(2) {
                                let w = if ch.len() == 2 { (ch[0] as u32) << 8 | ch[1] as u32 } else { ch[0] as u32 };
                                items.push(Emit::Byte(w as u8));
                                items.push(Emit::Byte((w >> 8) as u8));
                            }
                        }
                        (DataKind::P, DataEl::Val(v)) => items.push(Emit::Val16(v.clone())),
                        (DataKind::BP, DataEl::Val(v)) => items.push(Emit::Val8(v.clone())),
                        _ => return Err("E104 a pointer list takes labels".into()),
                    }
                }
                let size = |v: &[Emit]| -> usize {
                    v.iter().map(|e| match e {
                        Emit::Val16(_) => 2,
                        Emit::Label(_) => 0,
                        _ => 1,
                    }).sum()
                };
                if let Some(n) = len {
                    let want = (n.max(0) as usize) * unit as usize;
                    let have = size(&items);
                    if have > want {
                        self.warning(0, Some(114), format!("E114 The specified data length of {} is less than the actual data length of {}. The specified length has been ignored.", n, have / unit as usize));
                    } else {
                        // the last byte or word is replicated (p. 18)
                        let last: Vec<Emit> = if unit == 2 { items[items.len().saturating_sub(2)..].to_vec() } else { items[items.len().saturating_sub(1)..].to_vec() };
                        let mut have = have;
                        while have < want && !last.is_empty() {
                            items.extend(last.iter().cloned());
                            have += unit as usize;
                        }
                    }
                }
                out = items;
            }
        }
        self.code_seen = true;
        if out.is_empty() {
            // B.0: marks a position (CLOSE B.0;)
            self.define_pending();
        }
        self.emit(out);
        if let Some(e) = err {
            return Err(e);
        }
        Ok(())
    }

    fn finish(mut self) -> Module {
        // labels still pending at the end apply to the end of their location
        self.define_pending_error();
        for (i, s) in self.loc_size.iter().enumerate() {
            self.m.locations[i].size = *s;
        }
        // values that do not depend on where the locations are placed are resolved now:
        // label1-label2 in one location (LS-7) and DUMMY offsets (IX-4)
        let mut kept = Vec::new();
        for f in std::mem::take(&mut self.m.fixups) {
            match self.constant_value(&f.val) {
                Some(v) => {
                    let at = f.at as usize;
                    self.m.code[at] = (v & 0xFF) as u8;
                    if f.width == 2 {
                        self.m.code[at + 1] = ((v >> 8) & 0xFF) as u8;
                    }
                }
                None => kept.push(f),
            }
        }
        self.m.fixups = kept;
        // undefined labels (E108)
        let mut undefined: Vec<(String, usize)> = Vec::new();
        for f in &self.m.fixups {
            for (_, s) in &f.val.syms {
                if let Sym::Label(l) = s {
                    if !self.m.labels.contains_key(l) && !undefined.iter().any(|u| &u.0 == l) {
                        undefined.push((l.clone(), f.line));
                    }
                }
            }
        }
        for (l, line) in undefined {
            self.m.msgs.push(Msg {
                code: Some(108),
                warning: false,
                line: 0,
                listing_line: line,
                text: format!("E108 {} has not been defined as a label.", l),
            });
        }
        self.m
    }
}

impl State<'_> {
    /// The value if it is independent of the placement of the locations.
    fn constant_value(&self, v: &Val) -> Option<i64> {
        let mut x = v.k;
        let mut per_loc: HashMap<usize, i64> = HashMap::new();
        for (c, s) in &v.syms {
            let l = match s {
                Sym::Label(l) => l,
                Sym::Ext(_) => return None,
            };
            let (loc, off) = *self.m.labels.get(l)?;
            x += c * off as i64;
            if self.m.locations[loc].kind != LocKind::Dummy {
                *per_loc.entry(loc).or_insert(0) += c;
            }
        }
        if per_loc.values().all(|&c| c == 0) {
            Some(x)
        } else {
            None
        }
    }
}

fn is_directive(s: &Stmt) -> bool {
    matches!(
        s,
        Stmt::Title(_)
            | Stmt::Options(_)
            | Stmt::EntryExt(_)
            | Stmt::EntryInt(_)
            | Stmt::EntryInternal
            | Stmt::Location { .. }
            | Stmt::File(_)
            | Stmt::End
            | Stmt::Data { .. }
    )
}

fn code_of(e: &str) -> Option<u16> {
    let b = e.as_bytes();
    if b.len() >= 4 && b[0] == b'E' && b[1..4].iter().all(|c| c.is_ascii_digit()) {
        e[1..4].parse().ok()
    } else {
        None
    }
}

/// Render the compilation listing: line number, (location offset), object bytes, source;
/// then the symbol table and the error summary (SRC-18, TOOL-2).
pub fn render_listing(m: &Module) -> String {
    let mut s = String::new();
    s.push_str(&format!("{}\n\n", m.title));
    for l in &m.listing {
        let hex: Vec<String> = l.bytes.iter().map(|b| format!("{:02X}", b)).collect();
        let mut hexs = hex.join(" ");
        if hexs.len() > 23 {
            hexs.truncate(20);
            hexs.push_str("...");
        }
        match l.number {
            Some(n) => s.push_str(&format!("{:5} ({} {:5}) {:<23}  {}", n, l.loc, l.offset, hexs, l.text)),
            None => s.push_str(&format!("{:22} {:<23}  {}", "", "", l.text)),
        }
        if let Some(d) = l.stack {
            s.push_str(&format!("   [{}]", d));
        }
        s.push('\n');
        for msg in &l.msgs {
            s.push_str(&format!("      *** {}\n", msg));
        }
    }
    s.push_str("\nSYMBOL TABLE\n");
    for (name, (loc, off)) in &m.labels {
        if name.starts_with('%') {
            continue;
        }
        let refs: Vec<String> = m
            .fixups
            .iter()
            .filter(|f| f.val.syms.iter().any(|(_, s)| matches!(s, Sym::Label(n) if n == name)))
            .map(|f| f.line.to_string())
            .collect();
        if name.len() > 19 {
            s.push_str(&format!("{}\n{:19} ({} {:5})  {}\n", name, "", loc, off, refs.join(" ")));
        } else {
            s.push_str(&format!("{:19} ({} {:5})  {}\n", name, loc, off, refs.join(" ")));
        }
    }
    s.push_str("\nEXTERNAL ADDRESSES\n");
    for (n, off) in &m.entries {
        s.push_str(&format!("'{}' (0 {})\n", n, off));
    }
    for (n, off) in &m.interrupts {
        s.push_str(&format!("ENTRY({}) (0 {})\n", n, off));
    }
    s.push_str("\nLOCATIONS\n");
    for (i, l) in m.locations.iter().enumerate() {
        let name = match &l.kind {
            LocKind::Main => "(main)".to_string(),
            LocKind::Work => format!("WORK({})", m.title),
            LocKind::Named(n) => n.clone(),
            LocKind::Dummy => "DUMMY".to_string(),
        };
        if l.align > 1 {
            s.push_str(&format!("{} ({}, {}, {})\n", name, i, l.size, l.align));
        } else {
            s.push_str(&format!("{} ({}, {})\n", name, i, l.size));
        }
    }
    if !m.msgs.is_empty() {
        s.push_str("\nERRORS\n");
        for msg in &m.msgs {
            s.push_str(&format!("line {:5}: {}\n", msg.listing_line, msg.text));
        }
    }
    s
}
