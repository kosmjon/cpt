//! The real compilation listing `mol80_0001.pdf`: every code line must start at the offset
//! the listing prints in its "(location offset)" column (lines 4-33, offsets 0-134).
//!
//! The page shows only the routine; the labels it uses are supplied here (the DUMMY
//! offsets, memory words and routines), and "EOP"/"WAIT" are equated.

use mol80asm::{module, Options};

const PAGE: &[(usize, u32, &str)] = &[
    (4, 0, "       ENTRY('CM TYPING LINE');"),
    (5, 0, "       A,BC,DE,HL:STK;                Save work registers."),
    (6, 4, "       PBLOCK:HL;                     Locate the parameter block."),
    (7, 7, "       A:SAMT(H*)<L>;                 Save the move amount."),
    (8, 10, "       CFLAG(H*):A<L> A=0? /MRTN;     Return if communications from"),
    (9, 17, "       CSRCE(H*):A<L>;                 the screen is not selected."),
    (10, 20, "       A-1:A A>1? /MRTN;"),
    (11, 26, "       HL:DE<HL> SBF:HL;              If the bottom screen is blank,"),
    (12, 30, "       (HL):A A=\"EOP\"? /MRTN;         simply return."),
    (13, 36, "       CALL('CM LINE STATUS');        Else, check and record the status"),
    (14, 39, "       DE:HL<DE> A:SBCUR(H*)<L>;       of the first line on the bottom"),
    (15, 43, "MSCRL  SCURSL:A:B 0:A 1:C;            Move the cursor to position one"),
    (16, 50, "       CALL('DSCURSMOVE');             and scroll the display up one"),
    (17, 53, "       2:A CALL('DSS SCROLL');         line."),
    (18, 58, "       CALL('DSCURSSET');"),
    (19, 61, "       A/=0? /MEOT;                   Process end of page status."),
    (20, 65, "       CALL(TLINE);                   Transmit the typing line."),
    (21, 68, "       A=2? /MRTN;                    Return if a stop request or an"),
    (22, 73, "       A=1? /MEOT;                     error occurred."),
    (23, 78, "       CTAMT(H*):A<L> A/=0? /MEOT;    Return if transmission by line"),
    (24, 85, "       SAMT(H*):A<L>;                 Else, continue scrolling until"),
    (25, 88, "       A=4? /MSCRL;                    the selected amount has been"),
    (26, 93, "       A/=3? /MEOT;                    transmitted."),
    (27, 98, "       SBCUR(H*):B<L>;"),
    (28, 101, "       HL:DE<HL> SBF:HL CALL('CM LINE STATUS');"),
    (29, 108, "       DE:HL<DE> A:(HL) A+1-B:A A/=0? /MSCRL;"),
    (30, 116, "MEOT   CECHO(H*):A<L> A/=1? /MSIG;    If the data is being verified,"),
    (31, 124, "       \"WAIT\":A CALL(ECHO);           pause until reception stops."),
    (32, 129, "MSIG   3:A CALL('MTALERT');           Sound a beep when the selected"),
    (33, 134, "MRTN   STK:HL,DE,BC,A;                Restore registers and return."),
];

#[test]
fn listing_page_offsets() {
    let mut src = String::from("       TITLE('CM TEST');\n       EOP==3;\n       WAIT==1;\n");
    for (_, _, l) in PAGE {
        src.push_str(l);
        src.push('\n');
    }
    src.push_str("       RTN;\nTLINE  RTN;\nECHO   RTN;\nPBLOCK W(0);\nSBF    W(0);\nSCURSL B(0);\n");
    src.push_str("       LOCATION('DUMMY',256);\nSAMT   B;\nCFLAG  B;\nCSRCE  B;\nSBCUR  B;\nCTAMT  B;\nCECHO  B;\n       END;\n");
    let m = module::compile("page.mol", &src, &Options::default());
    assert!(!m.has_errors(), "{:?}", m.msgs);
    let mut bad = Vec::new();
    for (n, off, text) in PAGE {
        let l = m.listing.iter().find(|l| l.text == *text).expect("line in listing");
        if l.offset != *off {
            bad.push(format!("line {} starts at {} (listing: {}): {}", n, l.offset, off, text.trim()));
        }
    }
    let end = m.listing.iter().find(|l| l.text.contains("STK:HL,DE,BC,A")).unwrap();
    assert_eq!(end.bytes.len(), 4, "line 33 pops four registers");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
