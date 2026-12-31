//! The "Examples / Expansions" tables of the manual's chapters (pp. 15-61): each statement
//! must compile to the same code as its printed expansion.

use mol80asm::{module, Module, Options};

/// Labels and equates the examples refer to.
const PRELUDE: &str = "       TITLE('EXAMPLES');\n       MASK==15;\n       THREE==3;\n       ENTRYSIZE==6;\n";
const POSTLUDE: &str = "
       RTN;
WORD   W(0);
DELIM  B(0);
ITEM   W(0);
LIST   W(0,0,0);
STRING B.10(0);
MSG    B('Error - pedagogic syntax');
MSGEND ;
LOOP   RTN;
RETRY  RTN;
NEXT   RTN;
STARTUP RTN;
DIV3   RTN;
TAG0   RTN;
TAG1   RTN;
TAG2   RTN;
TAG3   RTN;
ENDP1  ;
P1     ;
       LOCATION(WORK);
STACK  B.256;
STKEND B.0;
       LOCATION('DUMMY',256);
CELL   B;
BCSAVE W;
TALLY  B;
ZERO   W;
CAT    B;
DOG    B;
BASE   W;
MARGIN B;
LIMIT  W;
KEY    B;
COUNTER W;
TABLE  B.10;
TABLEND B.0;
       END;
";

fn compile(line: &str) -> Module {
    let src = format!("{}       {};\n{}", PRELUDE, line, POSTLUDE);
    let m = module::compile("ex.mol", &src, &Options::default());
    assert!(!m.has_errors(), "{}: {:?}", line, m.msgs);
    m
}

/// The module's code with its references resolved against made-up location addresses
/// (location i at 1000H*(i+1)) and external addresses (from the name).
fn code(m: &Module) -> (Vec<u8>, Vec<(u32, u8, String)>) {
    use mol80asm::syntax::Sym;
    let mut c = m.code.clone();
    for f in &m.fixups {
        let mut v = f.val.k;
        for (k, s) in &f.val.syms {
            let a = match s {
                Sym::Label(l) => {
                    let (loc, off) = m.labels[l];
                    0x1000 * (loc as i64 + 1) + off as i64
                }
                Sym::Ext(n) => 0x8000 + n.bytes().map(|b| b as i64).sum::<i64>(),
            };
            v += k * a;
        }
        c[f.at as usize] = v as u8;
        if f.width == 2 {
            c[f.at as usize + 1] = (v >> 8) as u8;
        }
    }
    (c, Vec::new())
}

fn same(form: &str, expansion: &str) -> Option<String> {
    let a = code(&compile(form));
    let b = code(&compile(expansion));
    if a == b {
        None
    } else {
        Some(format!("{}\n    code      {:?}\n    expansion {:?}  ({})", form, a.0, b.0, expansion))
    }
}

const EXAMPLES: &[(&str, &str)] = &[
    // register transfers (pp. 26-28)
    ("DE:HL", "D:H E:L"),
    ("A:BC", "A:C 0:B"),
    ("C:BC", "0:B"),
    ("BC:A", "C:A"),
    ("DE:HL<DE>", "DE:HL/HL:DE"),
    ("HL:DE<HL>", "DE:HL/HL:DE"),
    ("HL:DE/DE:HL", "DE:HL/HL:DE"),
    ("BC:DE/DE:BC", "DE:HL/HL:DE BC:STK STK:HL/HL:STK STK:BC DE:HL/HL:DE"),
    ("BC:HL/HL:BC", "BC:STK STK:HL/HL:STK STK:BC"),
    ("DE:BC/BC:DE", "DE:HL/HL:DE BC:STK STK:HL/HL:STK STK:BC DE:HL/HL:DE"),
    ("HL:BC/BC:HL", "BC:STK STK:HL/HL:STK STK:BC"),
    ("NOT(A):A:L", "NOT(A):A A:L"),
    ("°A:A", "NOT(A):A"),
    ("DE:HL<DE>:BC", "DE:HL<DE> HL:BC"),
    ("DE:HL<DE>:A", "DE:HL<DE> L:A"),
    ("A:B:C:D", "A:B B:C C:D"),
    ("A**B:A:BC:STK", "A**B:A A:BC BC:STK"),
    ("DE+1:DE:HL<DE>", "DE+1:DE DE:HL<DE>"),
    // immediates (pp. 30-31)
    ("1,20:BC", "276:BC"),
    ("'AB':DE", "'A','B':DE"),
    ("'AB':DE", "65,66:DE"),
    // word macros (pp. 32-34)
    ("WORD:BC", "HL:STK WORD:HL:BC STK:HL"),
    ("WORD:DE", "DE:HL/HL:DE WORD:HL DE:HL/HL:DE"),
    ("BC:WORD", "HL:STK BC:HL:WORD STK:HL"),
    ("DE:WORD", "DE:HL/HL:DE HL:WORD DE:HL/HL:DE"),
    ("(HL):HL<B>", "(HL):B HL+1:HL (HL):H B:L"),
    ("(HL):BC<HL>", "(HL):C HL+1:HL (HL):B"),
    ("(DE):HL<A,DE>", "(DE):A A:L DE+1:DE (DE):A A:H"),
    ("(DE):HL<A>", "(DE):A A:L DE+1:DE (DE):A A:H DE-1:DE"),
    // p. 33 prints (BC):A A:D first; the appendix (p. 75) loads E first (decision Q4)
    ("(BC):DE<A,BC>", "(BC):A A:E BC+1:BC (BC):A A:D"),
    ("(BC):DE<A>", "(BC):A A:E BC+1:BC (BC):A A:D BC-1:BC"),
    ("DE:(HL)<HL>", "E:(HL) HL+1:HL D:(HL)"),
    ("DE:(HL)", "E:(HL) HL+1:HL D:(HL) HL-1:HL"),
    ("BC:(BC)<A,BC>", "C:A A:(BC) B:A BC+1:BC A:(BC)"),
    ("BC:(BC)<A>", "C:A A:(BC) B:A BC+1:BC A:(BC) BC-1:BC"),
    ("HL:(HL)<A,HL>", "H:A L:(HL) HL+1:HL A:(HL)"),
    ("HL:(HL)<A>", "H:A L:(HL) HL+1:HL A:(HL) HL-1:HL"),
    ("(HL):DE HL+1:HL", "(HL):DE<HL>"),
    ("(DE):BC<A> DE+1:DE", "(DE):BC<A,DE>"),
    ("(BC):HL<A> BC+1:BC", "(BC):HL<A,BC>"),
    ("HL:(HL)<A> HL+1:HL", "HL:(HL)<A,HL>"),
    ("BC:(HL) HL+1:HL", "BC:(HL)<HL>"),
    ("DE:(DE)<A> DE+1:DE", "DE:(DE)<A,DE>"),
    ("HL:(BC)<A> BC+1:BC", "HL:(BC)<A,BC>"),
    ("(HL):DE HL+2:HL", "(HL):DE<HL> HL+1:HL"),
    ("(DE):BC<A> DE+2:DE", "(DE):BC<A,DE> DE+1:DE"),
    ("HL:(HL)<A> HL+2:HL", "HL:(HL)<A,HL> HL+1:HL"),
    ("(HL):DE HL+\"THREE\":HL", "(HL):DE<HL> HL+2:HL"),
    ("HL:(BC)<A> BC+\"ENTRYSIZE\":BC", "HL:(BC)<A,BC> BC+5:BC"),
    ("(HL):DE HL-1:HL", "(HL):E HL+1:HL (HL):D HL-1:HL HL-1:HL"),
    ("STRING(8):A:DELIM", "STRING(8):A A:DELIM"),
    ("ITEM:HL:LIST(2)", "ITEM:HL HL:LIST(2)"),
    ("(HL):A:(DE)", "(HL):A A:(DE)"),
    ("(HL):HL<B>:BC", "(HL):HL<B> HL:BC"),
    ("A:BC:(HL) HL+2:HL", "A:BC BC:(HL) HL+2:HL"),
    // indexed (pp. 35-37)
    ("CELL(HL):C", "CALL('XILC') BP(CELL)"),
    ("BCSAVE(HL):BC", "CALL('XILBC') BP(BCSAVE)"),
    ("B:TALLY(HL)", "CALL('XISB') BP(TALLY)"),
    ("DE:ZERO(HL)", "CALL('XISDE') BP(ZERO)"),
    ("P(CAT(HL)):BC", "HL:STK P(CAT):BC HL+BC:HL HL:STK/STK:HL STK:BC"),
    ("P(DOG(HL)):DE", "HL:DE/DE:HL P(DOG):HL HL+DE:HL HL:DE/DE:HL"),
    ("P(BASE(HL)):HL", "DE:STK P(BASE):DE HL+DE:HL STK:DE"),
    ("CELL(H*):C<L>", "P(CELL):L (HL):C"),
    ("BCSAVE(H*):BC<L>", "P(BCSAVE):L (HL):C L+1:L (HL):B"),
    ("BASE(H*):HL", "P(BASE):L DE:STK (HL):E L+1:L (HL):D DE:HL<DE> STK:DE"),
    ("10:MARGIN(H*)<L>", "P(MARGIN):L 10:(HL)"),
    ("A:TALLY(H*)<L>", "P(TALLY):L A:(HL)"),
    ("BC:LIMIT(H*)<L>", "P(LIMIT):L C:(HL) L+1:L B:(HL)"),
    ("HL:BASE(H*)<L>", "DE:STK L:E P(BASE):L E:(HL) L+1:L H:(HL) STK:DE"),
    ("L:KEY(H*)<L>", "DE:STK L:E P(KEY):L E:(HL) STK:DE"),
    ("P(LIMIT(H*)):DE", "P(LIMIT):E H:D"),
    ("P(BASE(H*)):HL", "P(BASE):L"),
    ("P(CELL):A (HL+A):C", "P(CELL):A CALL('XLC')"),
    ("P(BCSAVE):A (HL+A):BC", "P(BCSAVE):A CALL('XLBC')"),
    ("P(TALLY):A B:(HL+A)", "P(TALLY):A CALL('XSB')"),
    ("P(ZERO):A DE:(HL+A)", "P(ZERO):A CALL('XSDE')"),
    // stack (pp. 38-41)
    ("SP:HL", "0:HL HL+SP:HL"),
    ("SP+3:SP", "SP+1:SP SP+1:SP SP+1:SP"),
    ("BC:STK/STK:BC", "STK:BC/BC:STK"),
    ("DE:STK/STK:DE", "STK:DE/DE:STK"),
    ("HL:STK/STK:HL", "STK:HL/HL:STK"),
    ("STK:DE/DE:STK", "DE:HL/HL:DE STK:HL/HL:STK DE:HL/HL:DE"),
    ("STK:BC/BC:STK", "STK:HL/HL:STK BC:STK STK:HL/HL:STK STK:BC STK:HL/HL:STK"),
    ("(HL):DE<HL>:STK", "(HL):DE<HL> DE:STK"),
    ("STK:DE:STK", "STK:DE DE:STK"),
    ("HL:STK:BC", "HL:STK STK:BC"),
    ("A,BC,DE,HL:STK", "A:STK BC:STK DE:STK HL:STK"),
    ("STK:HL,DE,BC,A", "STK:HL STK:DE STK:BC STK:A"),
    // shifts and divides (pp. 42-44)
    ("FC,A>*2:A,FC", "FC,A>*1:A,FC FC,A>*1:A,FC"),
    ("A<*3:A", "A<*1:A A<*1:A A<*1:A"),
    ("A/2:A", "0:FC<F> FC,A>*1:A,FC"),
    ("B/2:A", "B:A 0:FC<F> FC,A>*1:A,FC"),
    ("B/2:C", "A:STK B:A 0:FC<F> FC,A>*1:A,FC A:C STK:A"),
    ("B/2:C<A>", "B:A 0:FC<F> FC,A>*1:A,FC A:C"),
    ("BC/2:A", "B:A FC,A>*1:A,FC C:A FC,A>*1:A,FC"),
    ("BC/2:D<A>", "B:A FC,A>*1:A,FC C:A FC,A>*1:A,FC A:D"),
    ("BC/2:DE<A>", "0:FC<F> B:A FC,A>*1:A,FC A:D C:A FC,A>*1:A,FC A:E"),
    ("A/4:A", "FC,A>*1:A,FC FC,A>*1:A,FC A**63:A"),
    ("B/4:A", "B:A FC,A>*1:A,FC FC,A>*1:A,FC A**63:A"),
    ("B/4:C<A>", "B:A FC,A>*1:A,FC FC,A>*1:A,FC A**63:A A:C"),
    ("BC/4:A<DE>", "B:A FC,A>*1:A,FC A:D C:A FC,A>*1:A,FC A:E D:A FC,A>*1:A,FC E:A FC,A>*1:A,FC"),
    ("BC/4:A", "BC:STK B:A FC,A>*1:A,FC A:B C:A FC,A>*1:A,FC A:C B:A FC,A>*1:A,FC C:A FC,A>*1:A,FC STK:BC"),
    ("BC/4:D<A,B>", "B:A FC,A>*1:A,FC A:B C:A FC,A>*1:A,FC A:D B:A FC,A>*1:A,FC D:A FC,A>*1:A,FC A:D"),
    ("BC/4:DE<A>", "0:FC<F> B:A FC,A>*1:A,FC A:D C:A FC,A>*1:A,FC A:E 0:FC<F> D:A FC,A>*1:A,FC A:D E:A FC,A>*1:A,FC A:E"),
    ("A-1**\"MASK\":A", "A-1:A A**\"MASK\":A"),
    ("A+*B-*(HL):A", "A+*B:A A-*(HL):A"),
    ("A**15<*4:A", "A**15:A A<*4:A"),
    // arithmetic (pp. 46-51)
    ("A+1:B", "A:B B+1:B"),
    ("A+2:B", "A:B B+1:B B+1:B"),
    ("C+2:A", "C:A A+2:A"),
    ("(HL)-4:A", "(HL):A A-4:A"),
    ("D+3:D", "D+1:D D+1:D D+1:D"),
    ("D-2:E", "D:E E-1:E E-1:E"),
    ("A+3:BC", "A:C 0:B BC+1:BC BC+1:BC BC+1:BC"),
    ("HL+3:HL", "HL+1:HL HL+1:HL HL+1:HL"),
    ("DE-2:BC", "D:B E:C BC-1:BC BC-1:BC"),
    ("HL+2:HL<DE>", "HL+1:HL HL+1:HL"),
    ("HL-3:HL<DE>", "HL-1:HL HL-1:HL HL-1:HL"),
    ("HL+4:HL<BC>", "4:BC HL+BC:HL"),
    ("HL-5:HL<DE>", "-5:DE HL+DE:HL"),
    ("A*4:A", "A*2:A A*2:A"),
    ("HL*16:HL", "HL*2:HL HL*2:HL HL*2:HL HL*2:HL"),
    ("-B:A", "B:A NOT(A):A A+1:A"),
    ("-B:C<A>", "B:A NOT(A):A A:C C+1:C"),
    ("-BC:DE<A>", "B:A NOT(A):A A:D C:A NOT(A):A A:E DE+1:DE"),
    ("B-C:D<A>", "B:A A-C:A A:D"),
    ("B-C:(HL)<A>", "B:A A-C:A A:(HL)"),
    ("B-(HL):D<A>", "B:A A-(HL):A A:D"),
    ("(HL)-C:D<A>", "(HL):A A-C:A A:D"),
    ("B+C:DE<A>", "B:A A+C:A A:E 0:A A+FC+0:A A:D"),
    ("B-C:DE<A>", "B:A A-C:A A:E 0:A A+FC+0:A A:D"),
    ("A+BC:DE<A>", "A+C:A A:E B:A A+FC+0:A A:D"),
    ("H+BC:DE<A>", "H:A A+C:A A:E B:A A+FC+0:A A:D"),
    ("(HL)+BC:DE<A>", "(HL):A A+C:A A:E B:A A+FC+0:A A:D"),
    ("BC+(HL):DE<A>", "(HL):A A+C:A A:E B:A A+FC+0:A A:D"),
    ("BC+H:DE<A>", "H:A A+C:A A:E B:A A+FC+0:A A:D"),
    ("BC+A:DE<A>", "A+C:A A:E B:A A+FC+0:A A:D"),
    ("BC-A:DE<A>", "NOT(A):A A+C:A A:E B:A A+FC+255:A A:D DE+1:DE"),
    ("BC+A:DE", "A:STK A+C:A A:E B:A A+FC+0:A A:D STK:A"),
    ("BC+H:DE", "A:STK H:A A+C:A A:E B:A A+FC+0:A A:D STK:A"),
    ("BC-A:DE", "A:STK NOT(A):A A+C:A A:E B:A A+FC+255:A A:D DE+1:DE STK:A"),
    ("BC+DE:DE", "DE:HL/HL:DE HL+BC:HL DE:HL/HL:DE"),
    ("BC+DE:HL", "B:H C:L HL+DE:HL"),
    ("BC+HL:DE", "H:D L:E HL+BC:HL DE:HL/HL:DE"),
    ("BC+HL:HL", "HL+BC:HL"),
    ("DE+BC:DE", "DE:HL/HL:DE HL+BC:HL DE:HL/HL:DE"),
    ("DE+BC:HL", "D:H E:L HL+BC:HL"),
    ("DE+HL:DE", "DE:HL/HL:DE HL+DE:HL DE:HL/HL:DE"),
    ("DE+HL:HL", "HL+DE:HL"),
    ("HL+BC:DE", "H:D L:E HL+BC:HL DE:HL/HL:DE"),
    ("HL+DE:DE", "DE:HL/HL:DE HL+DE:HL DE:HL/HL:DE"),
    ("A*4+B:A", "A*4:A A+B:A"),
    ("HL*4+DE:HL", "HL*4:HL HL+DE:HL"),
    ("A/16+B-(HL):A", "A/16:A A+B:A A-(HL):A"),
    ("HL-A*16+3:HL", "A:STK NOT(A):A A+L:A A:L FNC? (H-1:H) HL+1:HL STK:A HL*2:HL HL*2:HL HL*2:HL HL*2:HL HL+1:HL HL+1:HL HL+1:HL"),
    ("HL*2+A/2-BC:HL", "HL*2:HL A:STK A+L:A A:L FC? (H+1:H) STK:A A:STK 0:FC<F> H:A FC,A>*1:A,FC A:H L:A FC,A>*1:A,FC A:L STK:A A:STK L:A A-C:A A:L H:A A-FC-B:A A:H STK:A"),
    ("0:FC", "1:FC NOT(FC):FC"),
    ("°FC:FC", "NOT(FC):FC"),
    // program flow (pp. 53-60)
    ("F(A)Z? /LOOP", "0:FC<F> FZ? /LOOP"),
    ("F(A)SP? /LOOP", "0:FC<F> FSP? /LOOP"),
    ("F(A)PO? /LOOP", "0:FC<F> FPO? /LOOP"),
    ("FZ(A)? /LOOP", "0:FC<F> FZ? /LOOP"),
    ("FNZ(A)? /LOOP", "0:FC<F> FNZ? /LOOP"),
    ("F(A)NZ? /LOOP", "0:FC<F> FNZ? /LOOP"),
    ("°FS(A)? /LOOP", "0:FC<F> FSP? /LOOP"),
    ("FP(A)E? /LOOP", "0:FC<F> FPE? /LOOP"),
    ("FS(A)=0? /LOOP", "0:FC<F> FSP? /LOOP"),
    ("FZ=1? /LOOP", "FZ? /LOOP"),
    ("FZ=0? /LOOP", "FNZ? /LOOP"),
    ("FZ/=0? /LOOP", "FZ? /LOOP"),
    ("NOT(FZ)? /LOOP", "FNZ? /LOOP"),
    ("°FC? /LOOP", "FNC? /LOOP"),
    ("FSN? /LOOP", "FSM? /LOOP"),
    ("A=128? /LOOP", "A<=>128 FZ? /LOOP"),
    ("A/=128? /LOOP", "A<=>128 FNZ? /LOOP"),
    ("A<128? /LOOP", "0:FC<F> FSP? /LOOP"),
    ("A>=128? /LOOP", "0:FC<F> FSM? /LOOP"),
    ("A>128? /LOOP", "A<=>129 FNC? /LOOP"),
    ("A<=128? /LOOP", "A<=>129 FC? /LOOP"),
    ("B=C<A>? /LOOP", "B:A A<=>C FZ? /LOOP"),
    ("B<C<A>? /LOOP", "B:A A<=>C FC? /LOOP"),
    ("B>C<A>? /LOOP", "C:A A<=>B FC? /LOOP"),
    ("BC=DE<A>? /LOOP", "B:A A<=>D FZ? (C:A A<=>E FZ? /LOOP)"),
    ("BC<DE<A>? /LOOP", "C:A A-E:A B:A A-FC-D:A FC? /LOOP"),
    ("BC>DE<A>? /LOOP", "E:A A-C:A D:A A-FC-B:A FC? /LOOP"),
    ("(HL)=C<A>? /LOOP", "(HL):A A<=>C FZ? /LOOP"),
    ("(HL)<C<A>? /LOOP", "(HL):A A<=>C FC? /LOOP"),
    ("(HL)>C<A>? /LOOP", "C:A A<=>(HL) FC? /LOOP"),
    ("A=0? /LOOP", "0:FC<F> FZ? /LOOP"),
    ("A/=0? /LOOP", "0:FC<F> FNZ? /LOOP"),
    ("A<0? /LOOP", "A<=>0 FC? /LOOP"),
    ("A>=0? /LOOP", "A<=>0 FNC? /LOOP"),
    ("A>0? /LOOP", "0:FC<F> FNZ? /LOOP"),
    ("A<=0? /LOOP", "A<=>1 FC? /LOOP"),
    ("B/=0? /LOOP", "B+1:B B-1:B FNZ? /LOOP"),
    ("(HL)=0? /LOOP", "(HL)+1:(HL) (HL)-1:(HL) FZ? /LOOP"),
    ("BC=0<A>? /LOOP", "B:A A+*C:A FZ? /LOOP"),
    ("B-1:B B/=0? /LOOP", "B-1:B FNZ? /LOOP"),
    ("B+1:B B=0? /LOOP", "B+1:B FZ? /LOOP"),
    ("(HL)-1:(HL) (HL)/=0? /LOOP", "(HL)-1:(HL) FNZ? /LOOP"),
    ("A>='a'? A<='z'? A-\"('a'-'A')\":A", "A>='a'? (A<='z'? A-32:A)"),
    ("/BC", "BC:STK RTN"),
    ("/DE", "DE:STK RTN"),
    ("/(STK)", "RTN"),
    ("/TAG0-TAG3(A)", "CALL('GN JUMP') B(4) P(TAG0,TAG1,TAG2,TAG3)"),
    ("FZ? CALL(STARTUP)", "FZ? CALL(STARTUP)"),
    // > with a register tests C and Z (p. 56): true when neither is set
    ("A>B? /LOOP", "A<=>B FNC? (FNZ? /LOOP)"),
    ("A<=B? /LOOP", "A<=>B FC? /LOOP FZ? /LOOP"),
    // pointers (pp. 30-31)
    ("P(MSGEND-MSG):A", "24:A"),
    ("P(STACK(257)):SP", "P(STKEND(1)):SP"),
    ("DEC(A):A", "DEC(A):A"),
];

#[test]
fn expansions() {
    let bad: Vec<String> = EXAMPLES.iter().filter_map(|(f, e)| same(f, e)).collect();
    assert!(bad.is_empty(), "{} of {} examples differ:\n{}", bad.len(), EXAMPLES.len(), bad.join("\n"));
}

/// Equate statements and their substitutions (p. 16).
#[test]
fn equates() {
    let cases: &[(&str, &str, &str)] = &[
        ("THIRTY==\"(4+CR*2)\"", "\"THIRTY\":A", "30:A"),
        ("FIVE==\"((CR-2)/2)\"", "\"FIVE\":A", "5:A"),
        ("TEN==\"('K'-'A')\"", "\"TEN\":A", "10:A"),
        ("TEN==10", "\"TEN\":A", "10:A"),
        ("TEN==A.H", "\"TEN\":A", "10:A"),
        ("TEN==\"LF\"", "\"TEN\":A", "10:A"),
        ("TEN==1010.B", "\"TEN\":A", "10:A"),
        ("TWELVE==\"(CR-2/2)\"", "\"TWELVE\":A", "12:A"),
        ("Letter#X=='x'", "STRING(\"Letter#X\"):A", "STRING(120):A"),
        ("Diphthong=='ph'", "\"Diphthong\":DE", "112,104:DE"),
        ("$MASK==11111110.B", "A**\"$MASK\":A", "A**254:A"),
        ("Unequal==FNZ", "\"Unequal\"? /RETRY", "FNZ? /RETRY"),
        ("L(P1)==P(ENDP1-P1)", "\"L(P1)\":A", "P(ENDP1-P1):A"),
        ("Saveregs==A,BC,DE,HL:STK", "\"Saveregs\"", "A,BC,DE,HL:STK"),
        ("Halve(BC)==(0:FC<F> B:A FC,A>*1:A,FC A:B C:A FC,A>*1:A,FC A:C)", "\"Halve(BC)\"", "BC/2:BC<A>"),
    ];
    let mut bad = Vec::new();
    for (eq, use_, want) in cases {
        let src = format!("{}       {};\n       {};\n{}", PRELUDE, eq, use_, POSTLUDE);
        let m = module::compile("eq.mol", &src, &Options::default());
        let w = compile(want);
        if m.has_errors() || code(&m) != code(&w) {
            bad.push(format!("{} / {}: {:?} {:?} want {:?}", eq, use_, m.msgs, m.code, w.code));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Data definitions (pp. 17-19).
#[test]
fn data_definitions() {
    let src = format!(
        "{}{}",
        PRELUDE,
        "SESAME B.3('ABC');
CLOSE  B.0;
SERIES B(1,3,6,10);
MSG1   B(\"CR\",'This is a header with a ');
       B('blank line both before and after.',\"CR\",\"CR\");
MSG2   B.10(\"CR\");
MSG3   B('The command needs a closing ''',\"RP\",'''.');
MSG4   B(\"LP\",'Balanced parentheses are still unacceptable.',\"RP\");
MSG5   B('Watch out',\"EX\");
MIX    W.5(0,'XY',\"(CR*256+LF)\");
TABLES P(SESAME,CLOSE,SERIES);
TLTH   BP(CLOSE-SESAME,SERIES-CLOSE);
EXTAB  P('GN M TABLE');
       LOCATION(WORK);
TIMER  B.5;
TIMERL B;
       END;
"
    );
    let m = module::compile("data.mol", &src, &Options::default());
    assert!(!m.has_errors(), "{:?}", m.msgs);
    let c = &m.code;
    assert_eq!(&c[0..3], b"ABC");
    assert_eq!(m.labels["CLOSE"], (0, 3));
    assert_eq!(&c[3..7], &[1, 3, 6, 10]);
    assert_eq!(c[7], 13);
    let msg2 = m.labels["MSG2"].1 as usize;
    assert_eq!(&c[msg2..msg2 + 10], &[13; 10]);
    let msg3 = m.labels["MSG3"].1 as usize;
    assert_eq!(&c[msg3..msg3 + 30], b"The command needs a closing ')'.".get(0..30).unwrap().to_vec().as_slice());
    let mix = m.labels["MIX"].1 as usize;
    assert_eq!(&c[mix..mix + 10], &[0, 0, b'Y', b'X', 10, 13, 10, 13, 10, 13]);
    let tlth = m.labels["TLTH"].1 as usize;
    assert_eq!(m.code.len(), tlth + 2 + 2);
    assert_eq!(m.labels["TIMERL"], (1, 5));
    assert_eq!(m.locations[1].size, 6);
}

/// FILE statements and the source library (pp. 22-23).
#[test]
fn file_library() {
    let lib = "/FILE MT TIMER.\n        LOCATION('MT TIMER');\n*\nTIMER  B.5;     Overflow counters.\nTIMERL B;       Basic counter.\n/FILE (END).\n/FILE (END OF LIBRARY).\n";
    let mut opts = Options::default();
    opts.library.add_text(lib).unwrap();
    let src = "       TITLE('USES TIMER');\n       TIMERL:A;\n       RTN;\n        FILE('MT TIMER');\n* ---- End of external file.\n       END;\n";
    let m = module::compile("t.mol", src, &opts);
    assert!(!m.has_errors(), "{:?}", m.msgs);
    assert_eq!(m.labels["TIMERL"], (1, 5));
    assert!(matches!(&m.locations[1].kind, module::LocKind::Named(n) if n == "MT TIMER"));
}

/// Conditional compilation (pp. 21-22).
#[test]
fn conditional_compilation() {
    let src = "       TITLE('COND');\n.[ARABIC]\n       1:A;\n.\n.[8000]\n       2:A;\n.\n.[ARABIC]+[8000]\n       3:A;\n.\n.[ARABIC]*[8000]\n       4:A;\n.\n       END;\n";
    let m = module::compile("c.mol", src, &Options::default());
    assert!(!m.has_errors(), "{:?}", m.msgs);
    assert_eq!(m.code, vec![62, 2, 62, 3]);
}

/// Line and comment rules (pp. 7-9) and the error messages (pp. 68-70).
#[test]
fn line_rules() {
    let m = module::compile("e.mol", "       TITLE('E');\n       A:B\n       END;\n", &Options::default());
    assert!(m.msgs.iter().any(|x| x.code == Some(101)), "{:?}", m.msgs);
    // the line is still compiled, after three PAUSE bytes
    assert_eq!(m.code, vec![71, 0, 0, 0]);
    let m = module::compile("e.mol", "       TITLE('E');\n       A:B; comment; more\n       END;\n", &Options::default());
    assert!(m.msgs.iter().any(|x| x.code == Some(110)), "{:?}", m.msgs);
    let m = module::compile("e.mol", "       TITLE('E');\n       A:B;\n", &Options::default());
    assert!(m.msgs.iter().any(|x| x.code == Some(115)), "{:?}", m.msgs);
    let m = module::compile("e.mol", "       TITLE('E');\n       /NOWHERE;\n       END;\n", &Options::default());
    assert!(m.msgs.iter().any(|x| x.code == Some(108)), "{:?}", m.msgs);
    let m = module::compile("e.mol", "       TITLE('E');\nX      RTN;\nX      RTN;\n       END;\n", &Options::default());
    assert!(m.msgs.iter().any(|x| x.code == Some(107)), "{:?}", m.msgs);
    let m = module::compile("e.mol", "       A:B;\n       TITLE('LATE');\n       END;\n", &Options::default());
    assert!(m.msgs.iter().any(|x| x.code == Some(121)), "{:?}", m.msgs);
    let m = module::compile("e.mol", "       TITLE('E');\n       \"UNDEF\":A;\n       END;\n", &Options::default());
    assert!(m.msgs.iter().any(|x| x.code == Some(102)), "{:?}", m.msgs);
    // comment lines and page ejects
    let m = module::compile("e.mol", "* comment; with semicolons; fine\n** eject\n*** hidden\n; also a comment\n       TITLE('E');\n       END;\n", &Options::default());
    assert!(!m.has_errors(), "{:?}", m.msgs);
    // a label alone on a line applies to the next statement that generates code
    let m = module::compile("e.mol", "       TITLE('E');\n       A:B;\nLONGLABEL ;\n       C:D;\n       END;\n", &Options::default());
    assert_eq!(m.labels["LONGLABEL"], (0, 1));
}
