//! Abstract syntax tree for MOL80.
//!
//! The parser produces this AST from the token stream; codegen (future work) walks it with
//! the ISA table to emit 8080 bytes. Encoding is deliberately NOT decided here — the AST
//! captures the *shape* of each instruction and leaves opcode selection to the ISA layer.

use crate::token::{FlagKind, Reg, Span};

/// A whole program: a sequence of lines.
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub lines: Vec<Line>,
}

/// One source line: an optional label plus one item.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub label: Option<String>,
    pub item: Item,
    pub span: Span,
}

/// The content of a line after any label.
#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    /// Blank or comment-only line (possibly just a label).
    Empty,
    /// A data-movement instruction: `src : dst`.
    Move { src: Operand, dst: Operand },
    /// An arithmetic/logic operation targeting A: e.g. `A + B : A`.
    AluOp {
        op: AluOp,
        /// Left operand of the operation (usually A).
        lhs: Operand,
        /// Right operand (register, memory, or immediate).
        rhs: Operand,
        /// Destination (usually A).
        dst: Operand,
    },
    /// An unconditional jump: `/ target`.
    Jump { target: JumpTarget },
    /// A flag-test conditional jump: `Fx=0? /target` or `Fx=1? /target`.
    CondJump {
        flag: FlagKind,
        /// The flag value tested (0 or 1).
        value: u8,
        target: JumpTarget,
    },
    /// A structured conditional block: `cond ? ( body )`.
    CondBlock {
        cond: Condition,
        body: Vec<Line>,
    },
    /// A subroutine call: `CALL(target)`.
    Call { target: JumpTarget },
    /// An unconditional return. Primary spelling `RTN`; `/(STK)` is a rare synonym.
    Return,
    /// A conditional return on a PSW flag: `Fx=0? RTN` / `Fx=1? RTN`.
    CondReturn { flag: FlagKind, value: u8 },
    /// A conditional call on a PSW flag: `Fx=v? CALL(s)` (CNZ/CZ/.../CM). [CONFIRMED from scan]
    CondCall { flag: FlagKind, value: u8, target: JumpTarget },
    /// `A=x? /target`: compare A with a register (CMP r) or an immediate (CPI n, opcode 254),
    /// then jump if equal.
    CompareJump { rhs: Operand, target: JumpTarget },
    /// `A=x? RTN`: compare A with a register or immediate, then return if equal.
    CompareReturn { rhs: Operand },
    /// Push a register pair onto the stack: `rp:STK`.
    Push { rp: Reg },
    /// Pop a register pair from the stack: `STK:rp`.
    Pop { rp: Reg },
    /// Register-indirect jump to the address in HL: `/HL` (PCHL).
    JumpHL,
    /// Exchange of two register pairs via the dual-move form `a:b/b:a`.
    ///
    /// `DE:HL/HL:DE` is the canonical case and maps to the single XCHG opcode. Other pair
    /// swaps have no dedicated 8080 instruction and expand to a push/copy/pop sequence; the
    /// encoder decides. `first`/`second` are the two pairs being swapped.
    Exchange { first: Reg, second: Reg },
    /// 16-bit increment of a register pair: `rp+1:rp` (INX).
    IncPair { rp: Reg },
    /// 16-bit decrement of a register pair: `rp-1:rp` (DCX).
    DecPair { rp: Reg },
    /// 16-bit add into HL: `HL+rp:HL` (DAD); `HL*2:HL` is DAD H.
    AddPair { rp: Reg },

    // --- assembler directives (our-convention placeholder syntax; real MOL80 directive syntax
    //     is [VERIFY] from the manual) ---
    /// `ORG addr` — set the location counter to `addr`.
    Org { addr: u16 },
    /// `DB item, item, ...` — define bytes (numbers 0..=255 and/or "strings").
    DefineBytes { items: Vec<DataItem> },
    /// `DW value, ...` — define 16-bit words (emitted little-endian).
    DefineWords { values: Vec<u16> },
    /// `DS count` — reserve `count` zero bytes.
    DefineSpace { count: u16 },

    /// A form that maps to fixed bytes, recognized by the parser. [CONFIRMED from scan]:
    ///   `1:FI` = EI (251), `0:FI` = DI (243), `0:FC<F>` = ORA A (183, clears carry and
    ///   sets the other flags from A), `0:A` = XRA A (175, zeroes A and sets flags).
    Fixed { bytes: Vec<u8>, asm: &'static str },

    /// Add/subtract with carry into A. [CONFIRMED from scan] `A+FC+r:A` = ADC r (136..143),
    /// `A+FC+n:A` = ACI n (206), `A-FC-n:A` = SBI n (222); `A-FC-r:A` = SBB r (152..159) by
    /// symmetry [VERIFY].
    CarryAlu { subtract: bool, rhs: Operand },

    // --- forms from the real listing page (`mol80_0001.pdf`) and the user's notes ---
    /// Several instructions from one statement: a push/pop list (`A,BC,DE,HL:STK`,
    /// `STK:HL,DE,BC,A`) or a repeated increment (`HL+3:HL` = three INX H).
    Many(Vec<Item>),
    /// `ENTRY('name')`: an external entry point at the next instruction. Other modules call
    /// it as `CALL('name')`. [CONFIRMED from a listing page]
    Entry { name: String },
    /// `ENTRY(n)`, n = 0..7: the next instruction is the handler for RST n, and the
    /// assembler puts `JMP handler` in the restart vector at 8n. [form from the user's notes;
    /// that it fills the vector is our assumption]
    Interrupt { level: u8 },
    /// A comparison of A followed by an action: `A/=0? /X`, `A<4? RTN`, `A=3? CALL(X)`.
    /// (`A=x? /X` and `A=x? RTN` keep their own items, CompareJump and CompareReturn.)
    CompareAction { op: CmpOp, rhs: Operand, action: CondAction },
    /// A field of a work block: `(HL+n):r` loads, `r:(HL+n)` stores.
    ///   * With a using register, `A:(HL+3)<L>` is `n:L` then the move through (HL) (the
    ///     block is page-aligned). [CONCEPT CONFIRMED by the user]
    ///   * Without one, it calls the CPT run-time field routine for r through its vector
    ///     at 0070H-00A9H, followed by the byte n; all registers are kept. [HYPOTHESIS: how
    ///     the CPT code is built; see `codegen::FIELD_VECTORS`]
    FieldMove { load: bool, reg: Reg, offset: u8, using: Option<Reg> },
}

/// The comparisons of A that can precede an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    /// `A=x?`: Z set.
    Eq,
    /// `A/=x?`: Z clear. [CONFIRMED from a listing page]
    Ne,
    /// `A<x?`: unsigned less, carry set. [our convention]
    Lt,
    /// `A>=x?`: unsigned greater or equal, carry clear. [our convention]
    Ge,
}

/// What a comparison of A does when it holds.
#[derive(Debug, Clone, PartialEq)]
pub enum CondAction {
    Jump(JumpTarget),
    Return,
    Call(JumpTarget),
}

/// An item in a `DB` directive: a single byte value or a string (each char becomes a byte).
#[derive(Debug, Clone, PartialEq)]
pub enum DataItem {
    Byte(u8),
    Str(String),
}

/// Operands that appear on either side of `:` or in ALU operations.
#[derive(Debug, Clone, PartialEq)]
pub enum Operand {
    /// A register / memory / stack operand.
    Reg(Reg),
    /// An immediate numeric value.
    Imm(i64),
    /// A symbolic reference (label/symbol name), resolved later.
    Symbol(String),
    /// An I/O port: `PORT(n)`. `A:PORT(n)` = OUT n, `PORT(n):A` = IN n. [CONFIRMED from scan]
    Port(u8),
    /// A flag as a destination, e.g. `FI` in `1:FI` or `FC` in `0:FC<F>`.
    Flag(FlagKind),
    /// A direct memory address (a `VAR` symbol): `s:A`=LDA, `A:s`=STA, `s:HL`=LHLD, `HL:s`=SHLD.
    /// [VERIFY] spelling; opcodes 58/50/42/34 decimal.
    Direct(i64),
    /// `(NAME)`: the memory at a label's address: `(X):A`=LDA, `A:(X)`=STA, `(X):HL`=LHLD,
    /// `HL:(X)`=SHLD. [our convention: on the real listing a bare label is its address]
    DirectSym(String),
    /// A label plus or minus a constant, as an immediate: `TABLE-7:HL` = LXI H,TABLE-7.
    SymbolOffset(String, i64),
    /// `(HL+n)` (only in a `FieldMove`).
    Field(i64),
}

/// Target of a jump: an address, a label, or (future) an expression.
#[derive(Debug, Clone, PartialEq)]
pub enum JumpTarget {
    Label(String),
    Addr(i64),
    /// `'name'`: an external entry point (`ENTRY('name')` in some module). A call goes
    /// through the name's jump-table slot if a module has one (`/('name')`), otherwise
    /// straight to the entry.
    External(String),
}

/// Arithmetic/logical operators targeting A.
///
/// Logical spellings are tentative (`+*`=AND, `-*`=OR, `**`=XOR) and marked unverified in the
/// requirements; they are represented here so parsing can proceed and be corrected centrally.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AluOp {
    Add,
    Sub,
    /// `+*` — logical AND (tentative).
    And,
    /// `-*` — logical OR (tentative).
    Or,
    /// `**` — logical XOR (tentative).
    Xor,
}

/// A condition for a `cond ? ( ... )` block.
#[derive(Debug, Clone, PartialEq)]
pub enum Condition {
    /// A PSW flag test: `Fx=0?` / `Fx=1?`.
    Flag { flag: FlagKind, value: u8 },
    /// A register comparison: e.g. `A=B`.
    Compare { lhs: Operand, rhs: Operand },
}
