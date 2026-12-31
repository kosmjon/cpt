//! Two-pass code generation: AST -> 8080 machine code.
//!
//! Strategy: lower the AST into a flat list of [`Emit`] units. Each unit has a known size, so
//! pass 1 assigns addresses to labels by summing sizes, and pass 2 resolves label references
//! (now that all addresses are known) and produces the final byte image. Forward references
//! therefore work (Req 3.3).
//!
//! The structured constructs are lowered here:
//!   * `Fx=v? /target`      -> conditional JMP to target.
//!   * `cond ? ( body )`    -> compare + INVERTED conditional branch to an internal label
//!                             placed after the body, so the body runs only when cond holds.

use crate::ast::*;
use crate::diag::{Diagnostic, Diagnostics};
use crate::isa::table::PCHL;
use crate::isa::{
    cmp_reg, cond_call, cond_jump, cond_return, encode_alu, encode_dad, encode_dcx, encode_exchange,
    encode_inx, encode_move, pop_opcode, push_opcode, CALL, CPI, JMP, RET,
};
use crate::symbols::SymbolTable;
use crate::token::{FlagKind, Reg, Span};

/// Origin address for assembly (default 0). A future ORG directive will set this.
const DEFAULT_ORG: u16 = 0;

/// The CPT run-time's field routines: `CALL` one of these, followed by a byte n, moves a
/// register to or from the memory n bytes past HL, keeping every register. They are the
/// jump table at 0070H-00A9H of the CPT program disk (`.kiro/specs/cpt8000-emulator/
/// program-disk.md`, "The Multitasking Monitor"). [HYPOTHESIS: that MOL80 compiled a field
/// access with no using register, `(HL+n):A`, into such a call]
pub const FIELD_VECTORS: [(Reg, u16, u16); 10] = [
    // (register, load vector, store vector)
    (Reg::A, 0x0070, 0x008E),
    (Reg::B, 0x0073, 0x0091),
    (Reg::C, 0x0076, 0x0094),
    (Reg::D, 0x0079, 0x0097),
    (Reg::E, 0x007C, 0x009A),
    (Reg::H, 0x007F, 0x009D),
    (Reg::L, 0x0082, 0x00A0),
    (Reg::BC, 0x0085, 0x00A3),
    (Reg::DE, 0x0088, 0x00A6),
    (Reg::HL, 0x008B, 0x00A9),
];

/// A lowered emission unit.
#[derive(Debug, Clone)]
enum Emit {
    /// Literal bytes, known at lowering time.
    Bytes(Vec<u8>),
    /// A 3-byte instruction (opcode + 16-bit address) whose address is a label plus an
    /// addend. Resolved in pass 2: to `prefer` if that label exists, otherwise to `label`.
    AddrRef { opcode: u8, label: String, prefer: Option<String>, addend: i64, span: Span },
    /// Marks where an internal/user label resolves to the current address. Zero bytes.
    LabelDef(String),
    /// `ORG addr` — set the location counter. Forward moves zero-fill; backward is an error.
    Org { addr: u16, span: Span },
    /// `DS count` — reserve `count` zero bytes.
    Space(u16),
    /// `ENTRY(n)`: put `JMP <the current address>` in restart vector n (address 8n).
    Vector { level: u8, span: Span },
}

/// The symbol an external name `'X'` is defined as, and the one its jump-table slot is.
fn external_symbol(name: &str) -> String {
    format!("'{}'", name)
}
fn vector_symbol(name: &str) -> String {
    format!("vector '{}'", name)
}

/// A label as seen from a module: module-local in a multi-module assembly.
fn scoped(scope: &str, name: &str) -> String {
    if scope.is_empty() || name.starts_with('@') {
        name.to_string()
    } else {
        format!("{}.{}", scope, name)
    }
}

impl Emit {
    /// Size in bytes for the simple linear case. `Org` is handled specially by the passes
    /// (it repositions the counter rather than adding a fixed size), so it reports 0 here.
    fn size(&self) -> u16 {
        match self {
            Emit::Bytes(b) => b.len() as u16,
            Emit::AddrRef { .. } => 3,
            Emit::LabelDef(_) => 0,
            Emit::Org { .. } => 0,
            Emit::Space(n) => *n,
            Emit::Vector { .. } => 0,
        }
    }
}

/// A relocation record: a 16-bit address in the output that is relative to the module's origin
/// and must be adjusted when a linker places the module at a different base.
///
/// This is linker groundwork. The exact MOL80 object-module format is unknown ([VERIFY]), but
/// *any* relocatable scheme needs this information, so emitting it now is not a guess. Only
/// addresses derived from **in-module labels** are relocatable; addresses written as literal
/// constants by the programmer are absolute and get no record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relocation {
    /// Byte offset within `Assembly.bytes` of the low byte of the 16-bit address to patch.
    pub offset: u16,
    /// Width in bytes of the address field (always 2 for the current 8080 forms).
    pub width: u8,
    /// The label the address was resolved from (for debugging / listings).
    pub symbol: String,
}

/// Output of a successful assembly.
pub struct Assembly {
    pub origin: u16,
    pub bytes: Vec<u8>,
    /// Relocation records for the linker: positions of origin-relative 16-bit addresses.
    pub relocations: Vec<Relocation>,
    /// For each byte of `bytes`: true if the program produced it (code or data), false for
    /// a gap filled by `ORG`/`LOCATION` or space reserved by `DS`.
    pub emitted: Vec<bool>,
    /// Every external entry point (`ENTRY('name')`, and `RST n` for `ENTRY(n)`) and its
    /// address, sorted by address.
    pub entries: Vec<(String, u16)>,
}

/// Assemble a parsed program into bytes, collecting diagnostics. Returns `None` if errors
/// occurred (no partial binary is returned as if complete — Req 6.4).
pub fn assemble(program: &Program, diags: &mut Diagnostics) -> Option<Assembly> {
    assemble_modules(&[("", program)], diags)
}

/// Assemble several modules into one image. Each module's labels are its own (`scope` is
/// its name); modules reach each other only through external names: `ENTRY('X')` defines
/// one, `CALL('X')` calls it (through its jump-table slot `/('X')` if a module has one).
pub fn assemble_modules(modules: &[(&str, &Program)], diags: &mut Diagnostics) -> Option<Assembly> {
    let mut symbols = SymbolTable::new();
    let mut emits: Vec<Emit> = Vec::new();

    // --- Lowering: AST -> flat Emit list, allocating internal labels as needed. ---
    for (scope, program) in modules {
        for line in &program.lines {
            lower_line(line, scope, &mut emits, &mut symbols, diags);
        }
    }
    if diags.has_errors() {
        return None;
    }

    // --- Pass 1: assign addresses to every LabelDef, honoring ORG. ---
    // The origin is the address of the first emitted byte: if the program leads with an ORG,
    // that sets it; otherwise DEFAULT_ORG. We track the current address; ORG repositions it.
    let mut origin: Option<u16> = None;
    let mut addr = DEFAULT_ORG;
    for e in &emits {
        match e {
            Emit::Org { addr: target, span } => {
                if let Some(o) = origin {
                    // ORG after output has begun: only forward moves are supported (zero-fill).
                    if *target < addr {
                        diags.push(Diagnostic::error(
                            format!("ORG {:#06X} moves backward (current {:#06X})", target, addr),
                            *span,
                        ));
                    }
                    let _ = o;
                    addr = *target;
                } else {
                    // Leading ORG sets the origin.
                    origin = Some(*target);
                    addr = *target;
                }
            }
            Emit::LabelDef(name) => {
                if origin.is_none() {
                    origin = Some(DEFAULT_ORG);
                }
                symbols.define(name, addr, Span::new(0, 0, 0), diags);
            }
            Emit::Vector { level, .. } => {
                symbols.define(&format!("RST {}", level), addr, Span::new(0, 0, 0), diags);
            }
            _ => {
                if origin.is_none() {
                    origin = Some(DEFAULT_ORG);
                }
                addr = addr.wrapping_add(e.size());
            }
        }
    }
    if diags.has_errors() {
        return None;
    }
    let origin = origin.unwrap_or(DEFAULT_ORG);

    // --- Pass 2: resolve references, emit bytes, and record relocations. ---
    // Bytes go into a 64K image at the addresses pass 1 assigned; `written` marks what the
    // program produced, so the result can say which bytes are real (for --compare).
    let mut image = vec![0u8; 0x10000];
    let mut written = vec![false; 0x10000];
    let mut reserved_end: usize = origin as usize; // one past the highest byte (incl. DS)
    let mut lowest: usize = origin as usize;
    let mut abs_relocs: Vec<(usize, String)> = Vec::new();
    let mut addr: usize = origin as usize;
    let mut put = |at: usize, b: u8, diags: &mut Diagnostics, span: Span| {
        if at > 0xFFFF {
            diags.push(Diagnostic::error("the program runs past FFFFH", span));
            return;
        }
        if written[at] {
            diags.push(Diagnostic::error(format!("address {:04X}H is assembled twice", at), span));
        }
        image[at] = b;
        written[at] = true;
    };
    let nospan = Span::new(0, 0, 0);
    for e in &emits {
        match e {
            Emit::Bytes(b) => {
                for &x in b {
                    put(addr, x, diags, nospan);
                    addr += 1;
                }
            }
            Emit::Space(n) => addr += *n as usize,
            Emit::Org { addr: target, .. } => addr = *target as usize,
            Emit::LabelDef(_) => {}
            Emit::Vector { level, span } => {
                let at = *level as usize * 8;
                let target = addr as u16;
                put(at, 0xC3, diags, *span);
                put(at + 1, (target & 0xFF) as u8, diags, *span);
                put(at + 2, (target >> 8) as u8, diags, *span);
                lowest = lowest.min(at);
                reserved_end = reserved_end.max(at + 3);
            }
            Emit::AddrRef { opcode, label, prefer, addend, span } => {
                let (name, found) = match prefer.as_ref().and_then(|p| symbols.get(p).map(|a| (p, a))) {
                    Some((p, a)) => (p.clone(), Some(a)),
                    None => (label.clone(), symbols.get(label)),
                };
                match found {
                    Some(a) => {
                        let v = (a as i64 + addend) as u16;
                        put(addr, *opcode, diags, *span);
                        put(addr + 1, (v & 0xFF) as u8, diags, *span); // little-endian
                        put(addr + 2, (v >> 8) as u8, diags, *span);
                        // The 16-bit address is origin-relative: record a relocation.
                        abs_relocs.push((addr + 1, name));
                    }
                    None => {
                        let shown = label.rsplit('.').next().unwrap_or(label).to_string();
                        diags.push(
                            Diagnostic::error(format!("undefined label '{}'", label), *span)
                                .with_snippet(shown),
                        );
                    }
                }
                addr += 3;
            }
        }
        reserved_end = reserved_end.max(addr);
    }
    if diags.has_errors() {
        return None;
    }

    let origin = lowest.min(origin as usize);
    let end = reserved_end.max(origin);
    let bytes = image[origin..end].to_vec();
    let emitted = written[origin..end].to_vec();
    let relocations = abs_relocs
        .into_iter()
        .map(|(at, symbol)| Relocation { offset: (at - origin) as u16, width: 2, symbol })
        .collect();
    let mut entries: Vec<(String, u16)> = symbols
        .iter()
        .filter_map(|(name, a)| {
            if let Some(n) = name.strip_prefix('\'').and_then(|n| n.strip_suffix('\'')) {
                Some((n.to_string(), a))
            } else if name.starts_with("RST ") {
                Some((name.to_string(), a))
            } else {
                None
            }
        })
        .collect();
    entries.sort_by_key(|(n, a)| (*a, n.clone()));

    Some(Assembly { origin: origin as u16, bytes, relocations, emitted, entries })
}

fn lower_line(
    line: &Line,
    scope: &str,
    emits: &mut Vec<Emit>,
    symbols: &mut SymbolTable,
    diags: &mut Diagnostics,
) {
    if let Some(label) = &line.label {
        emits.push(Emit::LabelDef(scoped(scope, label)));
    }
    lower_item(&line.item, line.span, scope, emits, symbols, diags);
}

fn lower_item(
    item: &Item,
    span: Span,
    scope: &str,
    emits: &mut Vec<Emit>,
    symbols: &mut SymbolTable,
    diags: &mut Diagnostics,
) {
    match item {
        Item::Empty => {}

        // `SYMBOL:rp` — load a 16-bit immediate (a label address) into a register pair via LXI.
        // Lower to an AddrRef so codegen resolves the symbol (and records a relocation), rather
        // than the encoder's placeholder-0 path.
        Item::Move { src: Operand::Symbol(name), dst: Operand::Reg(rp) } if lxi_opcode(*rp).is_some() => {
            emits.push(Emit::AddrRef {
                opcode: lxi_opcode(*rp).unwrap(),
                label: scoped(scope, name),
                prefer: None,
                addend: 0,
                span,
            });
        }

        // `TABLE-7:HL`: LXI with a label plus a constant.
        Item::Move { src: Operand::SymbolOffset(name, off), dst: Operand::Reg(rp) } if lxi_opcode(*rp).is_some() => {
            emits.push(Emit::AddrRef {
                opcode: lxi_opcode(*rp).unwrap(),
                label: scoped(scope, name),
                prefer: None,
                addend: *off,
                span,
            });
        }

        // `(X):A` LDA, `A:(X)` STA, `(X):HL` LHLD, `HL:(X)` SHLD, X a label.
        Item::Move { src, dst } if matches!(src, Operand::DirectSym(_)) || matches!(dst, Operand::DirectSym(_)) => {
            let (opcode, name) = match (src, dst) {
                (Operand::DirectSym(n), Operand::Reg(Reg::A)) => (0x3A, n),
                (Operand::Reg(Reg::A), Operand::DirectSym(n)) => (0x32, n),
                (Operand::DirectSym(n), Operand::Reg(Reg::HL)) => (0x2A, n),
                (Operand::Reg(Reg::HL), Operand::DirectSym(n)) => (0x22, n),
                _ => {
                    diags.push(Diagnostic::error(
                        "memory at a label `(X)` pairs only with A or HL: (X):A, A:(X), (X):HL, HL:(X)",
                        span,
                    ));
                    return;
                }
            };
            emits.push(Emit::AddrRef { opcode, label: scoped(scope, name), prefer: None, addend: 0, span });
        }

        Item::Many(items) => {
            for it in items {
                lower_item(it, span, scope, emits, symbols, diags);
            }
        }

        // `ENTRY('X')`: X names the next instruction for every module.
        Item::Entry { name } => emits.push(Emit::LabelDef(external_symbol(name))),

        // `ENTRY(n)`: the next instruction handles RST n; its vector at 8n jumps here.
        Item::Interrupt { level } => emits.push(Emit::Vector { level: *level, span }),

        // A jump-table slot, `/('X')`: jump straight to the entry; calls to X come here.
        Item::Jump { target: JumpTarget::External(name) } => {
            emits.push(Emit::LabelDef(vector_symbol(name)));
            emits.push(Emit::AddrRef { opcode: JMP, label: external_symbol(name), prefer: None, addend: 0, span });
        }

        Item::CompareAction { op, rhs, action } => match compare_bytes(&Operand::Reg(Reg::A), rhs) {
            Ok(b) => {
                emits.push(Emit::Bytes(b));
                let (flag, value) = match op {
                    CmpOp::Eq => (FlagKind::Z, 1),
                    CmpOp::Ne => (FlagKind::Z, 0),
                    CmpOp::Lt => (FlagKind::C, 1),
                    CmpOp::Ge => (FlagKind::C, 0),
                };
                match action {
                    CondAction::Jump(t) => lower_jump(cond_jump(flag, value).opcode, t, span, scope, emits, diags),
                    CondAction::Call(t) => lower_jump(cond_call(flag, value).opcode, t, span, scope, emits, diags),
                    CondAction::Return => emits.push(Emit::Bytes(vec![cond_return(flag, value).opcode])),
                }
            }
            Err(m) => diags.push(Diagnostic::error(m, span)),
        },

        Item::FieldMove { load, reg, offset, using } => {
            if using.is_some() {
                // `n:L`, then the move through (HL): the block is page-aligned.
                let idx = crate::isa::table::reg_index(*reg).unwrap_or(7) as u8;
                let mov = if *load { 0x46 | idx << 3 } else { 0x70 | idx };
                emits.push(Emit::Bytes(vec![0x2E, *offset, mov]));
            } else {
                match FIELD_VECTORS.iter().find(|(r, _, _)| r == reg) {
                    Some((_, ld, st)) => {
                        let v = if *load { *ld } else { *st };
                        emits.push(Emit::Bytes(vec![CALL, (v & 0xFF) as u8, (v >> 8) as u8, *offset]));
                    }
                    None => diags.push(Diagnostic::error(format!("no field routine for {:?}", reg), span)),
                }
            }
        }

        Item::Move { src, dst } => match encode_move(src, dst) {
            Ok(b) => emits.push(Emit::Bytes(b)),
            Err(e) => diags.push(Diagnostic::error(format!("{:?}", e), span)),
        },

        Item::AluOp { op, lhs, rhs, dst } => match encode_alu(*op, lhs, rhs, dst) {
            Ok(b) => emits.push(Emit::Bytes(b)),
            Err(e) => diags.push(Diagnostic::error(format!("{:?}", e), span)),
        },

        Item::Jump { target } => lower_jump(JMP, target, span, scope, emits, diags),

        Item::CondJump { flag, value, target } => {
            let info = cond_jump(*flag, *value);
            lower_jump(info.opcode, target, span, scope, emits, diags);
        }

        Item::CondBlock { cond, body } => {
            lower_cond_block(cond, body, span, scope, emits, symbols, diags);
        }

        // `CALL(0)`..`CALL(7)` are RST 0..7: one byte 0xC7 + 8n, calling address 8n.
        // [CONFIRMED from scan] So `CALL(n)` with n < 8 is a restart, not a call to address n.
        Item::Call { target: JumpTarget::Addr(n @ 0..=7) } => {
            emits.push(Emit::Bytes(vec![0xC7 + 8 * (*n as u8)]));
        }

        Item::Call { target } => lower_jump(CALL, target, span, scope, emits, diags),

        // `Fx=v? CALL(s)`. As with plain CALL, a literal 0..7 means restart n (address 8n);
        // there is no conditional RST, so that becomes a conditional call to 8n.
        Item::CondCall { flag, value, target } => {
            let op = cond_call(*flag, *value).opcode;
            let target = match target {
                JumpTarget::Addr(n @ 0..=7) => JumpTarget::Addr(n * 8),
                t => t.clone(),
            };
            lower_jump(op, &target, span, scope, emits, diags);
        }

        Item::Return => emits.push(Emit::Bytes(vec![RET])),

        Item::CompareJump { rhs, target } => {
            match compare_bytes(&Operand::Reg(Reg::A), rhs) {
                Ok(b) => {
                    emits.push(Emit::Bytes(b));
                    lower_jump(cond_jump(FlagKind::Z, 1).opcode, target, span, scope, emits, diags);
                }
                Err(m) => diags.push(Diagnostic::error(m, span)),
            }
        }

        Item::CompareReturn { rhs } => match compare_bytes(&Operand::Reg(Reg::A), rhs) {
            Ok(b) => {
                emits.push(Emit::Bytes(b));
                emits.push(Emit::Bytes(vec![cond_return(FlagKind::Z, 1).opcode]));
            }
            Err(m) => diags.push(Diagnostic::error(m, span)),
        },

        Item::CondReturn { flag, value } => {
            let info = cond_return(*flag, *value);
            emits.push(Emit::Bytes(vec![info.opcode]));
        }

        Item::Push { rp } => match push_opcode(*rp) {
            Some(op) => emits.push(Emit::Bytes(vec![op])),
            None => diags.push(Diagnostic::error(
                format!("cannot PUSH {:?} (expected BC/DE/HL/PSW)", rp),
                span,
            )),
        },

        Item::Pop { rp } => match pop_opcode(*rp) {
            Some(op) => emits.push(Emit::Bytes(vec![op])),
            None => diags.push(Diagnostic::error(
                format!("cannot POP {:?} (expected BC/DE/HL/PSW)", rp),
                span,
            )),
        },

        Item::JumpHL => emits.push(Emit::Bytes(vec![PCHL])),

        Item::Exchange { first, second } => emit_or_err(encode_exchange(*first, *second), span, emits, diags),

        Item::IncPair { rp } => emit_or_err(encode_inx(*rp), span, emits, diags),

        Item::DecPair { rp } => emit_or_err(encode_dcx(*rp), span, emits, diags),

        Item::AddPair { rp } => emit_or_err(encode_dad(*rp), span, emits, diags),

        // --- directives ---
        Item::Org { addr } => emits.push(Emit::Org { addr: *addr, span }),

        Item::DefineBytes { items } => {
            let mut bytes = Vec::new();
            for it in items {
                match it {
                    crate::ast::DataItem::Byte(b) => bytes.push(*b),
                    crate::ast::DataItem::Str(s) => bytes.extend_from_slice(s.as_bytes()),
                }
            }
            emits.push(Emit::Bytes(bytes));
        }

        Item::DefineWords { values } => {
            let mut bytes = Vec::new();
            for v in values {
                bytes.push((v & 0xFF) as u8); // little-endian
                bytes.push((v >> 8) as u8);
            }
            emits.push(Emit::Bytes(bytes));
        }

        Item::DefineSpace { count } => emits.push(Emit::Space(*count)),

        Item::Fixed { bytes, .. } => emits.push(Emit::Bytes(bytes.clone())),

        Item::CarryAlu { subtract, rhs } => {
            let (reg_base, imm_op) = if *subtract { (0x98u8, 0xDEu8) } else { (0x88, 0xCE) };
            match rhs {
                // ADC A (143) and SBB A (159) are never used in MOL80. [CONFIRMED]
                Operand::Reg(Reg::A) => diags.push(Diagnostic::error(
                    if *subtract {
                        "`A-FC-A:A` (SBB A, opcode 159) is not a MOL80 instruction"
                    } else {
                        "`A+FC+A:A` (ADC A, opcode 143) is not a MOL80 instruction"
                    },
                    span,
                )),
                Operand::Reg(r) => match crate::isa::table::reg_index(*r) {
                    Some(i) => emits.push(Emit::Bytes(vec![reg_base + i as u8])),
                    None => diags.push(Diagnostic::error(
                        format!("cannot use {:?} in carry arithmetic", r),
                        span,
                    )),
                },
                Operand::Imm(n) if (-128..=255).contains(n) => {
                    emits.push(Emit::Bytes(vec![imm_op, (*n & 0xFF) as u8]))
                }
                Operand::Imm(n) => diags.push(Diagnostic::error(
                    format!("value {} does not fit in a byte", n),
                    span,
                )),
                other => diags.push(Diagnostic::error(
                    format!("carry arithmetic needs a register or number, got {:?}", other),
                    span,
                )),
            }
        }
    }
}

/// The LXI opcode for a register pair (B=0x01, D=0x11, H=0x21, SP=0x31), or None for non-pairs.
fn lxi_opcode(rp: Reg) -> Option<u8> {
    match rp {
        Reg::BC => Some(0x01),
        Reg::DE => Some(0x11),
        Reg::HL => Some(0x21),
        Reg::SP => Some(0x31),
        _ => None,
    }
}

/// Push encoded bytes, or record the encode error as a diagnostic.
fn emit_or_err(
    res: Result<Vec<u8>, crate::isa::EncodeError>,
    span: Span,
    emits: &mut Vec<Emit>,
    diags: &mut Diagnostics,
) {
    match res {
        Ok(b) => emits.push(Emit::Bytes(b)),
        Err(e) => diags.push(Diagnostic::error(format!("{:?}", e), span)),
    }
}

fn lower_jump(
    opcode: u8,
    target: &JumpTarget,
    span: Span,
    scope: &str,
    emits: &mut Vec<Emit>,
    _diags: &mut Diagnostics,
) {
    match target {
        JumpTarget::Label(name) => emits.push(Emit::AddrRef {
            opcode,
            label: scoped(scope, name),
            prefer: None,
            addend: 0,
            span,
        }),
        // `CALL('X')`: through X's jump-table slot if there is one, else to X itself.
        JumpTarget::External(name) => emits.push(Emit::AddrRef {
            opcode,
            label: external_symbol(name),
            prefer: Some(vector_symbol(name)),
            addend: 0,
            span,
        }),
        JumpTarget::Addr(a) => {
            let v = *a as u16;
            emits.push(Emit::Bytes(vec![opcode, (v & 0xFF) as u8, (v >> 8) as u8]));
        }
    }
}

/// Lower `cond ? ( body )`:
///   <compare for cond>
///   <conditional branch to @end when cond is FALSE>   (inverted sense)
///   <body>
///   @end:
fn lower_cond_block(
    cond: &Condition,
    body: &[Line],
    span: Span,
    scope: &str,
    emits: &mut Vec<Emit>,
    symbols: &mut SymbolTable,
    diags: &mut Diagnostics,
) {
    let end_label = symbols.fresh_internal();

    match cond {
        // Flag test: branch past the body when the flag does NOT hold (invert the value).
        Condition::Flag { flag, value } => {
            let inverted = if *value == 1 { 0 } else { 1 };
            let info = cond_jump(*flag, inverted);
            emits.push(Emit::AddrRef {
                opcode: info.opcode,
                label: end_label.clone(),
                prefer: None,
                addend: 0,
                span,
            });
        }
        // Register comparison, currently only equality `A=r`: CMP r, then JNZ @end
        // (skip the body when A != r). Other comparison operators await confirmation.
        Condition::Compare { lhs, rhs } => {
            lower_compare_eq(lhs, rhs, &end_label, span, emits, diags);
        }
    }

    // Body.
    for line in body {
        lower_line(line, scope, emits, symbols, diags);
    }

    // End marker.
    emits.push(Emit::LabelDef(end_label));
}

/// Bytes for `A = rhs`: `CMP r` for a register, `CPI n` (opcode 254) for an immediate.
/// The comparison leaves Z set when equal.
fn compare_bytes(lhs: &Operand, rhs: &Operand) -> Result<Vec<u8>, String> {
    if !matches!(lhs, Operand::Reg(Reg::A)) {
        return Err("only 'A = <register|number>' comparisons are supported so far".to_string());
    }
    match rhs {
        Operand::Reg(r) => cmp_reg(*r)
            .map(|op| vec![op])
            .ok_or_else(|| format!("cannot compare against {:?}", r)),
        Operand::Imm(n) if (0..=255).contains(n) => Ok(vec![CPI, *n as u8]),
        Operand::Imm(n) => Err(format!("comparison value {} out of range (0..=255)", n)),
        _ => Err("only 'A = <register|number>' comparisons are supported so far".to_string()),
    }
}

/// Lower an equality comparison `A = rhs` and branch to `end_label` when NOT equal (JNZ), so a
/// following block body runs only when equal.
fn lower_compare_eq(
    lhs: &Operand,
    rhs: &Operand,
    end_label: &str,
    span: Span,
    emits: &mut Vec<Emit>,
    diags: &mut Diagnostics,
) {
    match compare_bytes(lhs, rhs) {
        Ok(b) => {
            emits.push(Emit::Bytes(b));
            let info = cond_jump(FlagKind::Z, 0); // JNZ
            emits.push(Emit::AddrRef {
                opcode: info.opcode,
                label: end_label.to_string(),
                prefer: None,
                addend: 0,
                span,
            });
        }
        Err(m) => diags.push(Diagnostic::error(m, span)),
    }
}