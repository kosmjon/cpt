//! Tokens and source spans produced by the lexer.

/// A location in the source: 1-based line and column, plus a length in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub line: u32,
    pub col: u32,
    pub len: u32,
}

impl Span {
    pub fn new(line: u32, col: u32, len: u32) -> Self {
        Span { line, col, len }
    }
}

/// 8080 registers and register pairs, plus the MOL80 memory/stack operands.
///
/// MOL80 writes memory-at-HL as `(HL)` and the stack as `(STK)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reg {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
    /// `(HL)` — the 8080 "M" operand (memory addressed by HL).
    M,
    /// Register pair HL.
    HL,
    /// Register pair BC.
    BC,
    /// Register pair DE.
    DE,
    /// Stack pointer.
    SP,
    /// `(STK)` — the stack (PUSH/POP family).
    Stk,
    /// Program status word (A + flags), used by PUSH/POP PSW.
    Psw,
    /// `(BC)` — memory addressed by BC (STAX/LDAX B).
    AtBC,
    /// `(DE)` — memory addressed by DE (STAX/LDAX D).
    AtDE,
}

/// The PSW flags MOL80 can test: `FC`, `FP`, `FS`, `FZ`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagKind {
    /// Carry.
    C,
    /// Parity.
    P,
    /// Sign.
    S,
    /// Zero.
    Z,
    /// Interrupt enable (`FI`): only ever assigned (`1:FI` = EI, `0:FI` = DI), never tested.
    I,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    /// A label: the word starting in column 1 (does not end with a colon).
    Label(String),
    /// A bare identifier in the instruction field (label reference, symbol, etc.).
    Ident(String),
    /// A register / memory / stack operand keyword.
    Reg(Reg),
    /// A flag name: `FC`, `FP`, `FS`, `FZ`.
    Flag(FlagKind),
    /// A numeric literal (already parsed to its value).
    Num(i64),
    /// An I/O port operand `PORT(n)` (the parsed port number). [CONFIRMED from scan]
    Port(u8),
    /// A direct-memory variable address (from a `NAME VAR addr` symbol). [VERIFY]
    Var(i64),
    /// A double-quoted string literal (contents, unescaped). Used by the `DB` directive.
    Str(String),
    /// A single-quoted literal: an external name in `CALL('name')`, `/('name')` and
    /// `ENTRY('name')`, or a one-character constant (`'A'`). [CONFIRMED from a listing page]
    Ext(String),
    /// `(HL+n)`: the byte (or word) n bytes past the address in HL. [HYPOTHESIS, see ast]
    Field(i64),
    /// `(NAME)`: the memory at a label's address (direct load/store). [our convention]
    AtSym(String),

    // --- operators / punctuation ---
    /// `:` assign/move (source : destination).
    Colon,
    /// `/` jump.
    Slash,
    /// `?` conditional.
    Question,
    /// `=` comparison (as in `A=B?` or `FZ=1?`).
    Equal,
    /// `/=` not-equal comparison (as in `A/=0?`). [CONFIRMED from a listing page]
    NotEqual,
    /// `>=` comparison (unsigned, carry clear). [our convention, by analogy with `/=`]
    GtEq,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `,`
    Comma,
    /// `+` add.
    Plus,
    /// `-` subtract.
    Minus,
    /// `+*` logical AND (tentative).
    PlusStar,
    /// `-*` logical OR (tentative).
    MinusStar,
    /// `**` logical XOR (tentative).
    StarStar,
    /// `*` (bare star; e.g. appears in rotate forms).
    Star,
    /// `>` direction marker (appears in rotate forms); also closes a `<...>` annotation.
    Gt,
    /// `<` opens a side-effect annotation such as `<F>` (destroys flags).
    Lt,

    /// End of a logical line.
    Eol,
    /// End of input.
    Eof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span) -> Self {
        Token { kind, span }
    }
}
