//! The MOL80 forms seen on the real listing page (`mol80_0001.pdf`) and in the user's notes,
//! and multi-file assembly. The MT sources in `mt/` use all of them.

use mol80asm::{assemble_files, assemble_source};

/// Assemble one source and return its bytes, failing the test on any diagnostic.
fn bytes(src: &str) -> Vec<u8> {
    let out = assemble_source("t.mol", src);
    assert!(!out.diags.has_errors(), "diagnostics:\n{}", out.diags.render());
    out.assembly.unwrap().bytes
}

fn error(src: &str) -> String {
    let out = assemble_source("t.mol", src);
    assert!(out.diags.has_errors(), "expected an error for {:?}", src);
    out.diags.render()
}

#[test]
fn several_statements_per_line_and_comment_after_semicolon() {
    // `2:A CALL(X);   comment` : MVI A,2 ; CALL X ; the comment is ignored.
    let b = bytes("X        2:A CALL(X);    Scroll: up / one: line.\n");
    assert_eq!(b, vec![0x3E, 0x02, 0xCD, 0x00, 0x00]);
}

#[test]
fn a_comment_continues_on_a_line_starting_in_column_39() {
    // Statements in columns 8-38, the comment from column 39; its continuation line has
    // nothing before column 39, so it is all comment (even text that looks like code).
    let src = "X      2:A;                           Load two, then\n                                      A:B CALL(X) is not code.\n       RTN;\n";
    assert_eq!(bytes(src), vec![0x3E, 0x02, 0xC9]);
}

#[test]
fn a_blank_before_slash_starts_a_jump_not_an_exchange() {
    // `0:H /X` is MVI H,0 then JMP X; `DE:HL/HL:DE` (no blank) is still XCHG.
    assert_eq!(bytes("X        0:H /X;\n"), vec![0x26, 0x00, 0xC3, 0x00, 0x00]);
    assert_eq!(bytes("         DE:HL/HL:DE;\n"), vec![0xEB]);
}

#[test]
fn push_and_pop_lists_in_the_order_written() {
    assert_eq!(bytes("         A,BC,DE,HL:STK;\n"), vec![0xF5, 0xC5, 0xD5, 0xE5]);
    assert_eq!(bytes("         STK:HL,DE,BC,A;\n"), vec![0xE1, 0xD1, 0xC1, 0xF1]);
}

#[test]
fn radix_suffixes_and_equates() {
    // `NAME==value;` equates, used in quotes ("NAME") or bare.
    let src = "WAIT==1F.H;\nTWO==10.B;\n         \"WAIT\":A \"TWO\":B 0FFF5.H:HL;\n";
    assert_eq!(bytes(src), vec![0x3E, 0x1F, 0x06, 0x02, 0x21, 0xF5, 0xFF]);
}

#[test]
fn comparisons_with_actions() {
    let b = bytes("X        A/=3? /X A<4? RTN A>=6? CALL(X) A=H? CALL(X);\n");
    assert_eq!(
        b,
        vec![
            0xFE, 3, 0xC2, 0, 0, // CPI 3; JNZ X
            0xFE, 4, 0xD8, // CPI 4; RC
            0xFE, 6, 0xD4, 0, 0, // CPI 6; CNC X
            0xBC, 0xCC, 0, 0, // CMP H; CZ X
        ]
    );
}

#[test]
fn direct_memory_at_a_label_and_label_offsets() {
    let src = "         (V):A A:(V) (V):HL HL:(V) V-2:HL V:DE;\nV        WORD(0);\n";
    let b = bytes(src);
    // Six 3-byte instructions, so V is at 0012H.
    assert_eq!(&b[0..3], &[0x3A, 0x12, 0x00]);
    assert_eq!(&b[3..6], &[0x32, 0x12, 0x00]);
    assert_eq!(&b[6..9], &[0x2A, 0x12, 0x00]);
    assert_eq!(&b[9..12], &[0x22, 0x12, 0x00]);
    assert_eq!(&b[12..15], &[0x21, 0x10, 0x00]);
    assert_eq!(&b[15..18], &[0x11, 0x12, 0x00]);
}

#[test]
fn repeated_pair_increments() {
    // `DE+2:DE` is two INX D (the user's notes); `HL-3:HL` three DCX H.
    assert_eq!(bytes("         DE+2:DE HL-3:HL;\n"), vec![0x13, 0x13, 0x2B, 0x2B, 0x2B]);
}

#[test]
fn fields_with_and_without_a_using_register() {
    // `A:(HL+3)<L>` = MVI L,3; MOV M,A (the user's example).
    assert_eq!(bytes("         A:(HL+3)<L>;\n"), vec![0x2E, 0x03, 0x77]);
    assert_eq!(bytes("         (HL+5):B<L>;\n"), vec![0x2E, 0x05, 0x46]);
    // Without one: the CPT field routines with an inline offset.
    assert_eq!(bytes("         (HL+5):A A:(HL+5) BC:(HL+0);\n"),
        vec![0xCD, 0x70, 0x00, 5, 0xCD, 0x8E, 0x00, 5, 0xCD, 0xA3, 0x00, 0]);
    assert!(error("         A:(HL+3)<B>;\n").contains("using register"));
}

#[test]
fn data_location_and_title() {
    let src = "         TITLE('TEST MODULE');\n         LOCATION(10.H);\nT        BYTE(1,'A',0FF.H) WORD(1500);\n";
    let out = assemble_source("t.mol", src);
    assert!(!out.diags.has_errors(), "{}", out.diags.render());
    let a = out.assembly.unwrap();
    assert_eq!(a.origin, 0x10);
    assert_eq!(a.bytes, vec![1, b'A', 0xFF, 0xDC, 0x05]);
}

#[test]
fn interrupt_entry_fills_its_restart_vector() {
    let out = assemble_source("t.mol", "         LOCATION(100.H);\n         ENTRY(7);\n         1:FI RTN;\n");
    assert!(!out.diags.has_errors(), "{}", out.diags.render());
    let a = out.assembly.unwrap();
    assert_eq!(a.origin, 0x38);
    assert_eq!(&a.bytes[0..3], &[0xC3, 0x00, 0x01]);
    assert!(!a.emitted[3], "the gap up to 0100H is fill, not code");
    assert_eq!(&a.bytes[0x100 - 0x38..], &[0xFB, 0xC9]);
}

/// Externals across files: `CALL('X')` goes through X's jump-table slot when there is one,
/// labels stay local to their file, and equates are shared.
#[test]
fn multi_file_externals_go_through_the_jump_table() {
    let files = vec![
        ("DEFS.MOL".to_string(), "K==7;\n".to_string()),
        ("VECT.MOL".to_string(), "         LOCATION(40.H);\n         /('MTX');\n".to_string()),
        (
            "A.MOL".to_string(),
            "         LOCATION(100.H);\n         ENTRY('MTX');\nLP       \"K\":A RTN;\n".to_string(),
        ),
        (
            "B.MOL".to_string(),
            "LP       CALL('MTX') CALL('MTY') /LP;\n         ENTRY('MTY');\n         RTN;\n".to_string(),
        ),
    ];
    let out = assemble_files(&files);
    for d in &out.diags {
        assert!(!d.has_errors(), "{}", d.render());
    }
    let a = out.assembly.unwrap();
    let at = |addr: usize| &a.bytes[addr - a.origin as usize..];
    assert_eq!(&at(0x40)[..3], &[0xC3, 0x00, 0x01]); // the slot jumps to the entry
    assert_eq!(&at(0x100)[..3], &[0x3E, 7, 0xC9]); // A's LP, with the shared equate
    // B's CALL('MTX') uses the slot; MTY has none, so it is called directly. The jump goes
    // to B's own LP (0103H), not A's.
    assert_eq!(&at(0x103)[..9], &[0xCD, 0x40, 0x00, 0xCD, 0x0C, 0x01, 0xC3, 0x03, 0x01]);
    assert!(a.entries.contains(&("MTX".to_string(), 0x100)));
}

/// The re-created Multitasking Monitor (`mt/`) assembles, and spot checks against the CPT's
/// own bytes (from cpt.img's loaded system) at its entry points.
#[test]
fn mt_sources_assemble_to_the_cpt_bytes() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../mt/");
    let files: Vec<(String, String)> = ["MTDEFS.MOL", "MTVECT.MOL", "MTCORE.MOL", "MTSERV.MOL"]
        .iter()
        .map(|f| (f.to_string(), std::fs::read_to_string(format!("{}{}", dir, f)).unwrap()))
        .collect();
    let out = assemble_files(&files);
    for d in &out.diags {
        assert!(!d.has_errors(), "{}", d.render());
    }
    let a = out.assembly.unwrap();
    let at = |addr: usize, n: usize| a.bytes[addr - a.origin as usize..][..n].to_vec();
    // RST 7 -> the clock interrupt.
    assert_eq!(at(0x38, 3), vec![0xC3, 0x6F, 0x11]);
    // The jump table.
    assert_eq!(
        at(0x40, 0x30),
        vec![
            0xC3, 0x98, 0x0D, 0xC3, 0x43, 0x12, 0xC3, 0xDE, 0x12, 0xC3, 0xAF, 0x12, 0xC3, 0x57, 0x12,
            0xC9, 0x00, 0x00, 0xC3, 0x43, 0x11, 0xC9, 0x00, 0x00, 0xC3, 0xB4, 0x11, 0xC3, 0x72, 0x0F,
            0xC3, 0x03, 0x16, 0xC3, 0x1A, 0x15, 0xC3, 0xC1, 0x15, 0xC3, 0xDE, 0x15, 0xC3, 0xF2, 0x10,
            0xC9, 0x00, 0x00,
        ]
    );
    // MTALLOC: PUSH B; PUSH D; PUSH PSW; PUSH H; LXI H,14F0H; XRA A; CALL 11B4H.
    assert_eq!(at(0x0F72, 11), vec![0xC5, 0xD5, 0xF5, 0xE5, 0x21, 0xF0, 0x14, 0xAF, 0xCD, 0xB4, 0x11]);
    // MTSWITCH: LXI H,0; DAD SP; XCHG; LHLD 04A8H.
    assert_eq!(at(0x1143, 8), vec![0x21, 0x00, 0x00, 0x39, 0xEB, 0x2A, 0xA8, 0x04]);
    // The clock interrupt compares the interrupted address with MTSTART (LXI D,1257H).
    assert_eq!(at(0x1193, 3), vec![0x11, 0x57, 0x12]);
    // MTWAIT: PUSH H; LXI H,04F1H; ADD L.
    assert_eq!(at(0x15DE, 5), vec![0xE5, 0x21, 0xF1, 0x04, 0x85]);
    // MTBREAK's tick wait calls MTSWITCH through the jump table (CALL 0052H).
    assert_eq!(at(0x1624, 3), vec![0xCD, 0x52, 0x00]);
    // The last byte of the alert table and the end of MTSERV's code.
    assert_eq!(at(0x15C0, 1), vec![0xFF]);
    assert_eq!(at(0x1631, 1), vec![0xC9]);
}
