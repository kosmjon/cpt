# MOL80 assembler: gap analysis (current mol80asm against the manual)

> **Status:** historical. This compares the pre-manual `mol80asm` with the manual. The
> assembler has since been rebuilt to the manual (`design.md`, `tasks.md`), and the conflicts,
> missing features and extensions below were resolved by the decisions at the end of
> `requirements.md`. All 424 appendix rows now pass (`mol80asm/tests/instruction_set.rs`).

Compared: `mol80asm` as built from `mol80asm/src/` (release binary `target\release\mol80asm.exe`) against `requirements.md` (Part 1, language; Part 2, tool) and the 424-row `instruction-set.tsv`. No source file was changed. Scratch files are in `disk/spec/`: `tsvcheck.py` (encoding check), `tsvcheck.txt` (its full output), `tsvcheck.json`, `srcscan.py` / `srcscan.txt` (source usage counts), `_try.py` with `_c1.txt` / `_c2.txt` (hand tests).

Notation: "C n" is a conflict, "M n" a missing feature, "E n" an extension, all numbered in this file. File names are in `mol80asm/src/`. `*.mol` source counts come from `disk/spec/srcscan.txt` (parser view through `--ast`, plus text scans).

## Summary

`mol80asm` implements the part of MOL80 that was visible in the instruction scans, one listing page and the user's notes: single-instruction forms, the `Fx=v?` flag tests, `A=x?`-style compares, push/pop lists, `ENTRY`/`CALL` of external names, `==` equates and a few macros. Of the manual's 424 instruction-set rows, 71 assemble to the printed bytes, 28 assemble to different bytes, 324 are rejected and 1 cannot be instantiated. Most rejections are whole families the assembler does not have (work-register forms, chaining, divides, three-register arithmetic, register-pair compares, pointer notation `P(...)`, indexed forms, modern flag spellings). The 28 FAIL rows come from eight causes (C 1 to C 8 below). Beyond the instruction set, the manual's directive layer (OPTION, B/W/P/BP data definitions, LOCATION as storage, FILE, END, conditional compilation, E101-E122 messages) is absent, and several things the existing sources rely on (ORG, DB, DW, DS, EQU, VAR, `(NAME)`, `BYTE(`, `LOCATION(addr)`) are mol80asm's own.

| Item | Count |
|---|---:|
| Instruction-set rows checked | 424 |
| PASS (same bytes) | 71 |
| FAIL (different bytes) | 28 |
| REJECTED (error from mol80asm) | 324 |
| SKIPPED (cannot be instantiated) | 1 |
| Conflicts (mol80asm does something different from the manual) | 21 |
| Missing features (manual feature not supported at all), numbered entries | 52 |
| Extensions (mol80asm forms the manual does not have) | 15 |
| Existing source files scanned | 14 (2,067 lines) |

Two defects that go beyond spelling and are worth fixing first: `X=n? /s` for any register X other than A silently compiles as `A=n? /s` (C 5), and a bare label moved into an 8-bit register assembles as `MVI r,0` with no diagnostic (C 6).


## Encoding check

**Method.** `disk/spec/tsvcheck.py` reads every row of `instruction-set.tsv`, instantiates the form, writes a test file in the current mol80asm syntax, runs `mol80asm --bin`, and compares the bytes with the row's object code computed with the same values. Run with `python disk\spec\tsvcheck.py > disk\spec\tsvcheck.txt` (full output, one block per row, in `tsvcheck.txt`; machine-readable in `tsvcheck.json`).

Test file layout (statement at column 11, label in column 1; the prefix bytes are stripped before comparing):

```
          ORG 256
LAB       PAUSE            ; 0100H, one byte
          DS 6             ; 0101H-0106H
LAB2      PAUSE            ; 0107H
          ENTRY('XILA')    ; only when the object code contains *'XILA' etc.
          PAUSE
          <the instantiated form>
```

Instantiation values (instruction-set.md): `b`=B, `c`=C, `d`=D, `h`=H, `bc`=BC, `de`=DE, `hl`=HL (so `b:c` is `B:C` = 72); `n`=7, `-n`=-7 (byte 249), `nn`=1000, `-nn`=-1000, `m`=2 (so `m,n:de` is `2,7:DE` = 17 7 2); `s`, `loop`, `rel`, `rel2` = label `LAB` (0100H), `rel1` = `LAB2` (0107H); `abs`=4096, `abs1`=20, `abs2`=13, `offset`=5; `*x` is a 16-bit value, low byte first; library names `'XILA'` ... `'GNJUMP'` are `ENTRY` labels in the prefix; `end` (in `bc=de<A>? /s`) is the address after the instruction. Quoted characters are left as written. `P(...)` forms are tried literally, so they are rejected where mol80asm has no pointer notation.

Rules: PASS = same bytes. FAIL = assembles, different bytes. REJECTED = mol80asm exits with an error (first message shown). SKIPPED = cannot be instantiated. The nine rows whose object code is cut off with `...` in the manual are compared on the visible prefix and the printed total length; all nine are REJECTED, so no result depends on that rule. The only SKIPPED row is `/s0-sn(A)` (variable length table, object code cut off, cycles `?`); by hand, `/TAG0-TAG1(A)` is rejected ("expected an operand, found Minus"). The two rows the manual prints twice (`c-1:d`, `c-2:d`, p. 89) are checked twice and both REJECTED. Cycle counts and the `*end` oddity of `bc=de<A>? /s` are not checked.

**Causes of the 28 FAIL rows.**

| Rows | Cause | See |
|---:|---|---|
| 9 | logical operators `**`, `+*`, `-*` swapped (3 forms x n, r, (HL)) | C 1 |
| 2 | `A=0? /s`, `A/=0? /s`: mol80asm emits `CPI 0`, the manual `ORA A` | C 2 |
| 2 | `A<128? /s`, `A>=128? /s`: manual tests the sign flag, mol80asm `CPI 128` | C 3 |
| 6 | `r+1:r r=0? /loop` style pairs: mol80asm adds a compare, the manual uses the flags of the increment | C 4 |
| 2 | `b=0? /s`, `(HL)=0? /s`: lhs ignored, compiled as `A=0? /s` | C 5 |
| 4 | `s:A`, `s:BC`, `s:DE`, `s:HL`: bare label is an immediate, not memory | C 6 |
| 1 | `CALL(n)` with n=7 gives RST 7 (255) | C 7 |
| 2 | `BC:HL/HL:BC`, `HL:BC/BC:HL`: different (4-byte) sequence | C 8 |

**Results per section.**

| Section | PASS | FAIL | REJECTED | SKIPPED | Total |
|---|---:|---:|---:|---:|---:|
| Register-to-register transfers | 4 | 2 | 10 | 0 | 16 |
| Immediate-operand-to-register transfers | 6 | 0 | 23 | 0 | 29 |
| Memory-to-register transfers | 0 | 4 | 24 | 0 | 28 |
| Register-to-memory transfers | 0 | 0 | 31 | 0 | 31 |
| Immediate-operand-to-memory transfers | 2 | 0 | 4 | 0 | 6 |
| Indexed memory-to-register transfers | 0 | 0 | 20 | 0 | 20 |
| Stack operations | 16 | 0 | 7 | 0 | 23 |
| Transfers of control | 5 | 1 | 2 | 1 | 9 |
| Logical operations | 2 | 9 | 6 | 0 | 17 |
| Division by powers of 2 | 0 | 0 | 34 | 0 | 34 |
| Incrementing and single-precision addition | 9 | 3 | 24 | 0 | 36 |
| Decrementing and single-precision subtraction | 9 | 3 | 21 | 0 | 33 |
| Double-precision incrementing and decrementing | 2 | 0 | 20 | 0 | 22 |
| Double-precision addition and subtraction | 3 | 0 | 39 | 0 | 42 |
| Carry-flag manipulations | 3 | 0 | 3 | 0 | 6 |
| Input/output instructions | 6 | 0 | 2 | 0 | 8 |
| Basic flag tests | 0 | 0 | 16 | 0 | 16 |
| Comparisons to literal operands | 4 | 6 | 14 | 0 | 24 |
| Register-to-register comparisons | 0 | 0 | 24 | 0 | 24 |
| **Total** | **71** | **28** | **324** | **1** | **424** |

### FAIL: assembles, different bytes (28 rows)

**Register-to-register transfers**

| Form (page) | Assembled as | Expected | Got |
|---|---|---|---|
| `BC:HL/HL:BC` (p. 72) | `BC:HL/HL:BC` | 197 227 193 | 197 68 77 225 |
| `HL:BC/BC:HL` (p. 72) | `HL:BC/BC:HL` | 197 227 193 | 197 68 77 225 |

**Memory-to-register transfers**

| Form (page) | Assembled as | Expected | Got |
|---|---|---|---|
| `s:A` (p. 74) | `LAB:A` | 58 0 1 | 62 0 |
| `s:BC` (p. 75) | `LAB:BC` | 229 42 0 1 68 77 225 | 1 0 1 |
| `s:DE` (p. 75) | `LAB:DE` | 235 42 0 1 235 | 17 0 1 |
| `s:HL` (p. 75) | `LAB:HL` | 42 0 1 | 33 0 1 |

**Transfers of control**

| Form (page) | Assembled as | Expected | Got |
|---|---|---|---|
| `CALL(n)` (p. 82) | `CALL(7)` | 205 7 | 255 |

**Logical operations**

| Form (page) | Assembled as | Expected | Got |
|---|---|---|---|
| `A**n:A` (p. 82) | `A**7:A` | 230 7 | 238 7 |
| `A**c:A` (p. 82) | `A**C:A` | 161 | 169 |
| `A**(HL):A` (p. 82) | `A**(HL):A` | 166 | 174 |
| `A+*n:A` (p. 82) | `A+*7:A` | 246 7 | 230 7 |
| `A+*c:A` (p. 82) | `A+*C:A` | 177 | 161 |
| `A+*(HL):A` (p. 82) | `A+*(HL):A` | 182 | 166 |
| `A-*n:A` (p. 83) | `A-*7:A` | 238 7 | 246 7 |
| `A-*c:A` (p. 83) | `A-*C:A` | 169 | 177 |
| `A-*(HL):A` (p. 83) | `A-*(HL):A` | 174 | 182 |

**Incrementing and single-precision addition**

| Form (page) | Assembled as | Expected | Got |
|---|---|---|---|
| `A+1:A A=0? /loop` (p. 86) | `A+1:A A=0? /LAB` | 60 202 0 1 | 60 254 0 202 0 1 |
| `A+1:A A/=0? /loop` (p. 86) | `A+1:A A/=0? /LAB` | 60 194 0 1 | 60 254 0 194 0 1 |
| `b+1:b b=0? /loop` (p. 87) | `B+1:B B=0? /LAB` | 4 202 0 1 | 4 254 0 202 0 1 |

**Decrementing and single-precision subtraction**

| Form (page) | Assembled as | Expected | Got |
|---|---|---|---|
| `A-1:A A=0? /loop` (p. 88) | `A-1:A A=0? /LAB` | 61 202 0 1 | 61 254 0 202 0 1 |
| `A-1:A A/=0? /loop` (p. 88) | `A-1:A A/=0? /LAB` | 61 194 0 1 | 61 254 0 194 0 1 |
| `b-1:b b=0? /loop` (p. 89) | `B-1:B B=0? /LAB` | 5 202 0 1 | 5 254 0 202 0 1 |

**Comparisons to literal operands**

| Form (page) | Assembled as | Expected | Got |
|---|---|---|---|
| `A=0? /s` (p. 96) | `A=0? /LAB` | 183 202 0 1 | 254 0 202 0 1 |
| `A/=0? /s` (p. 96) | `A/=0? /LAB` | 183 194 0 1 | 254 0 194 0 1 |
| `A<128? /s` (p. 97) | `A<128? /LAB` | 183 242 0 1 | 254 128 218 0 1 |
| `A>=128? /s` (p. 97) | `A>=128? /LAB` | 183 250 0 1 | 254 128 210 0 1 |
| `b=0? /s` (p. 97) | `B=0? /LAB` | 4 5 202 0 1 | 254 0 202 0 1 |
| `(HL)=0? /s` (p. 97) | `(HL)=0? /LAB` | 52 53 202 0 1 | 254 0 202 0 1 |

### REJECTED: mol80asm reports an error (324 rows)

The error text is mol80asm's own, without file name; `Unsupported("...")` is the encoder's internal message.

**Register-to-register transfers** (10)

| Form (page) | Error |
|---|---|
| `°A:A` (p. 72) | unexpected character '°' |
| `b:bc` (p. 72) | Unsupported("MOV BC<-B") |
| `c:bc` (p. 72) | Unsupported("MOV BC<-C") |
| `bc:b` (p. 72) | Unsupported("MOV B<-BC") |
| `bc:d` (p. 72) | Unsupported("MOV D<-BC") |
| `bc:de` (p. 72) | Unsupported("MOV DE<-BC") |
| `BC:DE/DE:BC` (p. 72) | Unsupported("exchange BC<->DE") |
| `DE:BC/BC:DE` (p. 72) | Unsupported("exchange DE<->BC") |
| `DE:HL<DE>` (p. 72) | expected '<F>' or a using register such as '<L>' |
| `HL:DE<HL>` (p. 73) | expected '<F>' or a using register such as '<L>' |

**Immediate-operand-to-register transfers** (23)

| Form (page) | Error |
|---|---|
| `m,n:de` (p. 73) | a register list can only be pushed: `A,BC,DE,HL:STK` |
| `-n:A` (p. 73) | expected an operand, found Minus |
| `-n:b` (p. 73) | expected an operand, found Minus |
| `-nn:de` (p. 73) | expected an operand, found Minus |
| `-P(s):bc` (p. 73) | expected an operand, found Minus |
| `-P(s):HL` (p. 73) | expected an operand, found Minus |
| `'xy':de` (p. 73) | expected an operand, found Ext("xy") |
| `'x','y':de` (p. 73) | a register list can only be pushed: `A,BC,DE,HL:STK` |
| `P(rel):bc` (p. 74) | unexpected token after operand: LParen |
| `P(rel(abs)):de` (p. 74) | unexpected token after operand: LParen |
| `P(abs1-abs2):de` (p. 74) | unexpected token after operand: LParen |
| `P(abs1,abs2):de` (p. 74) | unexpected token after operand: LParen |
| `P(abs1-abs2):A` (p. 74) | unexpected token after operand: LParen |
| `-P(abs):de` (p. 74) | expected an operand, found Minus |
| `P(abs(HL)):BC` (p. 74) | unexpected token after operand: LParen |
| `P(abs(HL)):DE` (p. 74) | unexpected token after operand: LParen |
| `P(abs(HL)):HL` (p. 74) | unexpected token after operand: LParen |
| `P(rel(abs)(HL)):BC` (p. 74) | unexpected token after operand: LParen |
| `P(rel(abs)(HL)):DE` (p. 74) | unexpected token after operand: LParen |
| `P(rel(abs)(HL)):HL` (p. 74) | unexpected token after operand: LParen |
| `P(offset(H*)):BC` (p. 74) | unexpected token after operand: LParen |
| `P(offset(H*)):DE` (p. 74) | unexpected token after operand: LParen |
| `P(offset(H*)):HL` (p. 74) | unexpected token after operand: LParen |

**Memory-to-register transfers** (24)

| Form (page) | Error |
|---|---|
| `(BC):DE<A>` (p. 75) | a using register applies only to a field `(HL+n)` |
| `(BC):DE<A,BC>` (p. 75) | expected '>' to close the annotation |
| `(BC):DE<A> BC+1:BC` (p. 75) | a using register applies only to a field `(HL+n)` |
| `(BC):DE<A> BC+2:BC` (p. 75) | a using register applies only to a field `(HL+n)` |
| `(BC):HL<A>` (p. 75) | a using register applies only to a field `(HL+n)` |
| `(BC):HL<A,BC>` (p. 75) | expected '>' to close the annotation |
| `(BC):HL<A> BC+1:BC` (p. 75) | a using register applies only to a field `(HL+n)` |
| `(BC):HL<A> BC+2:BC` (p. 75) | a using register applies only to a field `(HL+n)` |
| `(DE):BC<A>` (p. 75) | a using register applies only to a field `(HL+n)` |
| `(DE):BC<A,DE>` (p. 75) | expected '>' to close the annotation |
| `(DE):BC<A> DE+1:DE` (p. 75) | a using register applies only to a field `(HL+n)` |
| `(DE):BC<A> DE+2:DE` (p. 75) | a using register applies only to a field `(HL+n)` |
| `(DE):HL<A>` (p. 75) | a using register applies only to a field `(HL+n)` |
| `(DE):HL<A,DE>` (p. 76) | expected '>' to close the annotation |
| `(DE):HL<A> DE+1:DE` (p. 76) | a using register applies only to a field `(HL+n)` |
| `(DE):HL<A> DE+2:DE` (p. 76) | a using register applies only to a field `(HL+n)` |
| `(HL):BC` (p. 76) | Unsupported("MOV BC<-M") |
| `(HL):BC<HL>` (p. 76) | expected '<F>' or a using register such as '<L>' |
| `(HL):BC HL+1:HL` (p. 76) | Unsupported("MOV BC<-M") |
| `(HL):BC HL+2:HL` (p. 76) | Unsupported("MOV BC<-M") |
| `(HL):DE` (p. 76) | Unsupported("MOV DE<-M") |
| `(HL):DE<HL>` (p. 76) | expected '<F>' or a using register such as '<L>' |
| `(HL):DE HL+1:HL` (p. 76) | Unsupported("MOV DE<-M") |
| `(HL):DE HL+2:HL` (p. 76) | Unsupported("MOV DE<-M") |

**Register-to-memory transfers** (31)

| Form (page) | Error |
|---|---|
| `A:s` (p. 76) | Unsupported("move Reg(A) : Symbol(\"LAB\")") |
| `BC:s` (p. 76) | Unsupported("move Reg(BC) : Symbol(\"LAB\")") |
| `DE:s` (p. 76) | Unsupported("move Reg(DE) : Symbol(\"LAB\")") |
| `HL:s` (p. 76) | Unsupported("move Reg(HL) : Symbol(\"LAB\")") |
| `DE:(BC)<A>` (p. 77) | a using register applies only to a field `(HL+n)` |
| `DE:(BC)<A,BC>` (p. 77) | expected '>' to close the annotation |
| `DE:(BC)<A> BC+1:BC` (p. 77) | a using register applies only to a field `(HL+n)` |
| `DE:(BC)<A> BC+2:BC` (p. 77) | a using register applies only to a field `(HL+n)` |
| `HL:(BC)<A,BC>` (p. 77) | expected '>' to close the annotation |
| `HL:(BC)<A> BC+1:BC` (p. 77) | a using register applies only to a field `(HL+n)` |
| `HL:(BC)<A> BC+2:BC` (p. 77) | a using register applies only to a field `(HL+n)` |
| `BC:(DE)<A>` (p. 77) | a using register applies only to a field `(HL+n)` |
| `BC:(DE)<A,DE>` (p. 77) | expected '>' to close the annotation |
| `BC:(DE)<A> DE+1:DE` (p. 77) | a using register applies only to a field `(HL+n)` |
| `BC:(DE)<A> DE+2:DE` (p. 77) | a using register applies only to a field `(HL+n)` |
| `HL:(DE)<A>` (p. 77) | a using register applies only to a field `(HL+n)` |
| `HL:(DE)<A,DE>` (p. 77) | expected '>' to close the annotation |
| `HL:(DE)<A> DE+1:DE` (p. 77) | a using register applies only to a field `(HL+n)` |
| `HL:(DE)<A> DE+2:DE` (p. 77) | a using register applies only to a field `(HL+n)` |
| `BC:(HL)` (p. 77) | Unsupported("MOV M<-BC") |
| `BC:(HL)<HL>` (p. 78) | expected '<F>' or a using register such as '<L>' |
| `BC:(HL) HL+1:HL` (p. 78) | Unsupported("MOV M<-BC") |
| `BC:(HL) HL+2:HL` (p. 78) | Unsupported("MOV M<-BC") |
| `DE:(HL)` (p. 78) | Unsupported("MOV M<-DE") |
| `DE:(HL)<HL>` (p. 78) | expected '<F>' or a using register such as '<L>' |
| `DE:(HL) HL+1:HL` (p. 78) | Unsupported("MOV M<-DE") |
| `DE:(HL) HL+2:HL` (p. 78) | Unsupported("MOV M<-DE") |
| `HL:(HL)<A>` (p. 78) | a using register applies only to a field `(HL+n)` |
| `HL:(HL)<A,HL>` (p. 78) | expected '>' to close the annotation |
| `HL:(HL)<A> HL+1:HL` (p. 78) | a using register applies only to a field `(HL+n)` |
| `HL:(HL)<A> HL+2:HL` (p. 78) | a using register applies only to a field `(HL+n)` |

**Immediate-operand-to-memory transfers** (4)

| Form (page) | Error |
|---|---|
| `-n:(HL)` (p. 78) | expected an operand, found Minus |
| `P(s):(HL)` (p. 78) | unexpected token after operand: LParen |
| `P(rel1-rel2):(HL)` (p. 79) | unexpected token after operand: LParen |
| `P(s(offset)):(HL)` (p. 79) | unexpected token after operand: LParen |

**Indexed memory-to-register transfers** (20)

| Form (page) | Error |
|---|---|
| `offset(HL):A` (p. 79) | unexpected token after operand: Reg(M) |
| `offset(HL):B` (p. 79) | unexpected token after operand: Reg(M) |
| `offset(HL):C` (p. 79) | unexpected token after operand: Reg(M) |
| `offset(HL):D` (p. 79) | unexpected token after operand: Reg(M) |
| `offset(HL):E` (p. 79) | unexpected token after operand: Reg(M) |
| `offset(HL):H` (p. 79) | unexpected token after operand: Reg(M) |
| `offset(HL):L` (p. 79) | unexpected token after operand: Reg(M) |
| `offset(HL):BC` (p. 79) | unexpected token after operand: Reg(M) |
| `offset(HL):DE` (p. 79) | unexpected token after operand: Reg(M) |
| `offset(HL):HL` (p. 79) | unexpected token after operand: Reg(M) |
| `offset(H*):A<L>` (p. 79) | unexpected token after operand: LParen |
| `offset(H*):B<L>` (p. 79) | unexpected token after operand: LParen |
| `offset(H*):C<L>` (p. 79) | unexpected token after operand: LParen |
| `offset(H*):D<L>` (p. 80) | unexpected token after operand: LParen |
| `offset(H*):E<L>` (p. 80) | unexpected token after operand: LParen |
| `offset(H*):H<L>` (p. 80) | unexpected token after operand: LParen |
| `offset(H*):L` (p. 80) | unexpected token after operand: LParen |
| `offset(H*):BC<L>` (p. 80) | unexpected token after operand: LParen |
| `offset(H*):DE<L>` (p. 80) | unexpected token after operand: LParen |
| `offset(H*):HL` (p. 80) | unexpected token after operand: LParen |

**Stack operations** (7)

| Form (page) | Error |
|---|---|
| `P(s):SP` (p. 80) | unexpected token after operand: LParen |
| `P(s(offset)):SP` (p. 80) | unexpected token after operand: LParen |
| `SP:HL` (p. 81) | Unsupported("MOV HL<-SP") |
| `BC:STK/STK:BC` (p. 81) | Unsupported("exchange BC<->Stk") |
| `DE:STK/STK:DE` (p. 81) | Unsupported("exchange DE<->Stk") |
| `STK:BC/BC:STK` (p. 81) | Unsupported("exchange Stk<->BC") |
| `STK:DE/DE:STK` (p. 81) | Unsupported("exchange Stk<->DE") |

**Transfers of control** (2)

| Form (page) | Error |
|---|---|
| `/BC` (p. 82) | expected a jump target (label or address), found Reg(BC) |
| `/DE` (p. 82) | expected a jump target (label or address), found Reg(DE) |

**Logical operations** (6)

| Form (page) | Error |
|---|---|
| `A>*2:A` (p. 83) | unexpected token after operand: Gt |
| `FC,A>*3:A,FC` (p. 83) | expected '=' after flag name |
| `A>*4:A` (p. 83) | unexpected token after operand: Gt |
| `A<*2:A` (p. 83) | expected an operand, found Star |
| `A,FC<*3:FC,A` (p. 83) | expected ':' |
| `A<*4:A` (p. 83) | expected an operand, found Star |

**Division by powers of 2** (34)

| Form (page) | Error |
|---|---|
| `A/2:A` (p. 83) | unexpected token after operand: Slash |
| `b/2:A` (p. 83) | unexpected token after operand: Slash |
| `b/2:b` (p. 83) | unexpected token after operand: Slash |
| `b/2:c` (p. 83) | unexpected token after operand: Slash |
| `b/2:(HL)` (p. 84) | unexpected token after operand: Slash |
| `(HL)/2:c` (p. 84) | unexpected token after operand: Slash |
| `(HL)/2:(HL)` (p. 84) | unexpected token after operand: Slash |
| `b/2:b<A>` (p. 84) | unexpected token after operand: Slash |
| `b/2:c<A>` (p. 84) | unexpected token after operand: Slash |
| `b/2:(HL)<A>` (p. 84) | unexpected token after operand: Slash |
| `(HL)/2:c<A>` (p. 84) | unexpected token after operand: Slash |
| `(HL)/2:(HL)<A>` (p. 84) | unexpected token after operand: Slash |
| `bc/2:A` (p. 84) | unexpected token after operand: Slash |
| `bc/2:d<A>` (p. 84) | unexpected token after operand: Slash |
| `bc/2:de` (p. 84) | unexpected token after operand: Slash |
| `bc/2:de<A>` (p. 84) | unexpected token after operand: Slash |
| `A/4:A` (p. 84) | unexpected token after operand: Slash |
| `b/4:A` (p. 84) | unexpected token after operand: Slash |
| `b/4:b` (p. 84) | unexpected token after operand: Slash |
| `b/4:c` (p. 84) | unexpected token after operand: Slash |
| `b/4:(HL)` (p. 85) | unexpected token after operand: Slash |
| `(HL)/4:c` (p. 85) | unexpected token after operand: Slash |
| `(HL)/4:(HL)` (p. 85) | unexpected token after operand: Slash |
| `b/4:b<A>` (p. 85) | unexpected token after operand: Slash |
| `b/4:c<A>` (p. 85) | unexpected token after operand: Slash |
| `b/4:(HL)<A>` (p. 85) | unexpected token after operand: Slash |
| `(HL)/4:c<A>` (p. 85) | unexpected token after operand: Slash |
| `(HL)/4:(HL)<A>` (p. 85) | unexpected token after operand: Slash |
| `bc/4:A` (p. 85) | unexpected token after operand: Slash |
| `bc/4:A<de>` (p. 85) | unexpected token after operand: Slash |
| `bc/4:d<A,b>` (p. 85) | unexpected token after operand: Slash |
| `bc/4:(HL)<A,b>` (p. 85) | unexpected token after operand: Slash |
| `bc/4:de` (p. 85) | unexpected token after operand: Slash |
| `bc/4:de<A>` (p. 85) | unexpected token after operand: Slash |

**Incrementing and single-precision addition** (24)

| Form (page) | Error |
|---|---|
| `A+1:b` (p. 86) | Unsupported("alu Add Reg(A),Imm(1) -> Reg(B)") |
| `A+2:b` (p. 86) | Unsupported("alu Add Reg(A),Imm(2) -> Reg(B)") |
| `A*2:A` (p. 86) | only 'HL*2:HL' uses '*' |
| `A*4:A` (p. 86) | only 'HL*2:HL' uses '*' |
| `A*8:A` (p. 86) | only 'HL*2:HL' uses '*' |
| `b+c:d<A>` (p. 86) | expected an operand, found Lt |
| `b+c:(HL)<A>` (p. 87) | expected an operand, found Lt |
| `b+(HL):d<A>` (p. 87) | expected an operand, found Lt |
| `b+(HL):(HL)<A>` (p. 87) | expected an operand, found Lt |
| `b+1:b b/=0? /loop` (p. 87) | only A can be compared |
| `b+2:b` (p. 87) | Unsupported("alu Add Reg(B),Imm(2) -> Reg(B)") |
| `b+3:b` (p. 87) | Unsupported("alu Add Reg(B),Imm(3) -> Reg(B)") |
| `c+n:A` (p. 87) | Unsupported("alu Add Reg(C),Imm(7) -> Reg(A)") |
| `c+1:d` (p. 87) | Unsupported("alu Add Reg(C),Imm(1) -> Reg(D)") |
| `c+2:d` (p. 87) | Unsupported("alu Add Reg(C),Imm(2) -> Reg(D)") |
| `(HL)+2:(HL)` (p. 87) | Unsupported("alu Add Reg(M),Imm(2) -> Reg(M)") |
| `(HL)+3:(HL)` (p. 87) | Unsupported("alu Add Reg(M),Imm(3) -> Reg(M)") |
| `(HL)+n:A` (p. 87) | Unsupported("alu Add Reg(M),Imm(7) -> Reg(A)") |
| `(HL)+1:c` (p. 87) | Unsupported("alu Add Reg(M),Imm(1) -> Reg(C)") |
| `(HL)+2:c` (p. 88) | Unsupported("alu Add Reg(M),Imm(2) -> Reg(C)") |
| `(HL)+c:d<A>` (p. 88) | expected an operand, found Lt |
| `(HL)+c:(HL)<A>` (p. 88) | expected an operand, found Lt |
| `(HL)+(HL):d<A>` (p. 88) | expected an operand, found Lt |
| `(HL)+(HL):(HL)<A>` (p. 88) | expected an operand, found Lt |

**Decrementing and single-precision subtraction** (21)

| Form (page) | Error |
|---|---|
| `A-1:b` (p. 88) | Unsupported("alu Sub Reg(A),Imm(1) -> Reg(B)") |
| `A-2:b` (p. 88) | Unsupported("alu Sub Reg(A),Imm(2) -> Reg(B)") |
| `b-1:b b/=0? /loop` (p. 89) | only A can be compared |
| `b-2:b` (p. 89) | Unsupported("alu Sub Reg(B),Imm(2) -> Reg(B)") |
| `b-3:b` (p. 89) | Unsupported("alu Sub Reg(B),Imm(3) -> Reg(B)") |
| `c-n:A` (p. 89) | Unsupported("alu Sub Reg(C),Imm(7) -> Reg(A)") |
| `c-1:d` (p. 89) | Unsupported("alu Sub Reg(C),Imm(1) -> Reg(D)") |
| `c-2:d` (p. 89) | Unsupported("alu Sub Reg(C),Imm(2) -> Reg(D)") |
| `b-c:d<A>` (p. 89) | expected an operand, found Lt |
| `b-c:(HL)<A>` (p. 89) | expected an operand, found Lt |
| `b-(HL):d<A>` (p. 89) | expected an operand, found Lt |
| `b-(HL):(HL)<A>` (p. 89) | expected an operand, found Lt |
| `c-1:d` (p. 89) | Unsupported("alu Sub Reg(C),Imm(1) -> Reg(D)") |
| `c-2:d` (p. 89) | Unsupported("alu Sub Reg(C),Imm(2) -> Reg(D)") |
| `(HL)-2:(HL)` (p. 90) | Unsupported("alu Sub Reg(M),Imm(2) -> Reg(M)") |
| `(HL)-3:(HL)` (p. 90) | Unsupported("alu Sub Reg(M),Imm(3) -> Reg(M)") |
| `(HL)-n:A` (p. 90) | Unsupported("alu Sub Reg(M),Imm(7) -> Reg(A)") |
| `(HL)-1:c` (p. 90) | Unsupported("alu Sub Reg(M),Imm(1) -> Reg(C)") |
| `(HL)-2:c` (p. 90) | Unsupported("alu Sub Reg(M),Imm(2) -> Reg(C)") |
| `(HL)-c:d<A>` (p. 90) | expected an operand, found Lt |
| `(HL)-c:(HL)<A>` (p. 90) | expected an operand, found Lt |

**Double-precision incrementing and decrementing** (20)

| Form (page) | Error |
|---|---|
| `A+1:bc` (p. 90) | Unsupported("alu Add Reg(A),Imm(1) -> Reg(BC)") |
| `A+2:de` (p. 90) | Unsupported("alu Add Reg(A),Imm(2) -> Reg(DE)") |
| `A+3:hl` (p. 90) | Unsupported("alu Add Reg(A),Imm(3) -> Reg(HL)") |
| `b+1:bc` (p. 90) | Unsupported("alu Add Reg(B),Imm(1) -> Reg(BC)") |
| `b+2:de` (p. 90) | Unsupported("alu Add Reg(B),Imm(2) -> Reg(DE)") |
| `b+3:hl` (p. 90) | Unsupported("alu Add Reg(B),Imm(3) -> Reg(HL)") |
| `A-1:bc` (p. 90) | Unsupported("alu Sub Reg(A),Imm(1) -> Reg(BC)") |
| `A-2:de` (p. 90) | Unsupported("alu Sub Reg(A),Imm(2) -> Reg(DE)") |
| `A-3:hl` (p. 91) | Unsupported("alu Sub Reg(A),Imm(3) -> Reg(HL)") |
| `b-1:bc` (p. 91) | Unsupported("alu Sub Reg(B),Imm(1) -> Reg(BC)") |
| `b-2:de` (p. 91) | Unsupported("alu Sub Reg(B),Imm(2) -> Reg(DE)") |
| `b-3:hl` (p. 91) | Unsupported("alu Sub Reg(B),Imm(3) -> Reg(HL)") |
| `bc+2:de` (p. 91) | Unsupported("alu Add Reg(BC),Imm(2) -> Reg(DE)") |
| `bc+3:hl` (p. 91) | Unsupported("alu Add Reg(BC),Imm(3) -> Reg(HL)") |
| `bc-2:de` (p. 91) | Unsupported("alu Sub Reg(BC),Imm(2) -> Reg(DE)") |
| `bc-3:hl` (p. 91) | Unsupported("alu Sub Reg(BC),Imm(3) -> Reg(HL)") |
| `HL+2:HL<DE>` (p. 91) | expected an operand, found Lt |
| `HL-3:HL<DE>` (p. 91) | expected an operand, found Lt |
| `HL+4:HL<BC>` (p. 91) | expected an operand, found Lt |
| `HL-5:HL<DE>` (p. 91) | expected an operand, found Lt |

**Double-precision addition and subtraction** (39)

| Form (page) | Error |
|---|---|
| `b+c:de<A>` (p. 91) | expected an operand, found Lt |
| `b+(HL):de<A>` (p. 92) | expected an operand, found Lt |
| `(HL)+c:de<A>` (p. 92) | expected an operand, found Lt |
| `(HL)+(HL):de<A>` (p. 92) | expected an operand, found Lt |
| `b-c:de<A>` (p. 92) | expected an operand, found Lt |
| `b-(HL):de<A>` (p. 92) | expected an operand, found Lt |
| `(HL)-c:de<A>` (p. 92) | expected an operand, found Lt |
| `A+bc:de<A>` (p. 92) | expected an operand, found Lt |
| `h+bc:de<A>` (p. 92) | expected an operand, found Lt |
| `(HL)+bc:de<A>` (p. 92) | expected an operand, found Lt |
| `bc+A:de<A>` (p. 92) | expected an operand, found Lt |
| `bc+h:de<A>` (p. 92) | expected an operand, found Lt |
| `bc+(HL):de<A>` (p. 92) | expected an operand, found Lt |
| `bc-A:de<A>` (p. 92) | expected an operand, found Lt |
| `bc-h:de<A>` (p. 92) | expected an operand, found Lt |
| `bc-(HL):de<A>` (p. 92) | expected an operand, found Lt |
| `bc+A:de` (p. 92) | Unsupported("alu Add Reg(BC),Reg(A) -> Reg(DE)") |
| `bc+h:de` (p. 93) | Unsupported("alu Add Reg(BC),Reg(H) -> Reg(DE)") |
| `bc+(HL):de` (p. 93) | Unsupported("alu Add Reg(BC),Reg(M) -> Reg(DE)") |
| `bc-A:de` (p. 93) | Unsupported("alu Sub Reg(BC),Reg(A) -> Reg(DE)") |
| `bc-h:de` (p. 93) | Unsupported("alu Sub Reg(BC),Reg(H) -> Reg(DE)") |
| `bc-(HL):de` (p. 93) | Unsupported("alu Sub Reg(BC),Reg(M) -> Reg(DE)") |
| `BC+DE:DE` (p. 93) | Unsupported("alu Add Reg(BC),Reg(DE) -> Reg(DE)") |
| `BC+DE:HL` (p. 93) | Unsupported("alu Add Reg(BC),Reg(DE) -> Reg(HL)") |
| `BC+HL:DE` (p. 93) | Unsupported("alu Add Reg(BC),Reg(HL) -> Reg(DE)") |
| `BC+HL:HL` (p. 93) | Unsupported("alu Add Reg(BC),Reg(HL) -> Reg(HL)") |
| `DE+BC:DE` (p. 93) | unsupported 16-bit pair operation |
| `DE+BC:HL` (p. 93) | Unsupported("alu Add Reg(DE),Reg(BC) -> Reg(HL)") |
| `DE+HL:DE` (p. 93) | unsupported 16-bit pair operation |
| `DE+HL:HL` (p. 93) | Unsupported("alu Add Reg(DE),Reg(HL) -> Reg(HL)") |
| `HL+BC:DE` (p. 93) | Unsupported("alu Add Reg(HL),Reg(BC) -> Reg(DE)") |
| `HL+DE:DE` (p. 93) | Unsupported("alu Add Reg(HL),Reg(DE) -> Reg(DE)") |
| `BC+DE:HL<A>` (p. 94) | expected an operand, found Lt |
| `bc-de:hl<A>` (p. 94) | expected an operand, found Lt |
| `hl+de:BC<A>` (p. 94) | expected an operand, found Lt |
| `hl-de:bc<A>` (p. 94) | expected an operand, found Lt |
| `-b:A` (p. 94) | expected an operand, found Minus |
| `-b:c<A>` (p. 94) | expected an operand, found Minus |
| `-bc:de<A>` (p. 94) | expected an operand, found Minus |

**Carry-flag manipulations** (3)

| Form (page) | Error |
|---|---|
| `°FC:FC` (p. 94) | unexpected character '°'  [°] / C:\Users\jonko\AppData\Local\Temp\tmpb0___akf\t.mol:5:14: error: expected '=' after flag name |
| `0:FC` (p. 94) | clearing carry destroys the other flags; write `0:FC<F>` |
| `FC,FC,FC,FC,FC,FC,FC,FC:A` (p. 94) | expected '=' after flag name |

**Input/output instructions** (2)

| Form (page) | Error |
|---|---|
| `PAUSE(2)` (p. 95) | expected an operand, found LParen |
| `PAUSE(3)` (p. 95) | expected an operand, found LParen |

**Basic flag tests** (16)

| Form (page) | Error |
|---|---|
| `FZ? /s` (p. 95) | expected '=' after flag name |
| `FNZ? /s` (p. 95) | unexpected token after operand: Question |
| `FSP? /s` (p. 95) | unexpected token after operand: Question |
| `FSM? /s` (p. 95) | unexpected token after operand: Question |
| `FSN? /s` (p. 95) | unexpected token after operand: Question |
| `FC? /s` (p. 95) | expected '=' after flag name |
| `FNC? /s` (p. 96) | unexpected token after operand: Question |
| `FPE? /s` (p. 96) | unexpected token after operand: Question |
| `FPO? /s` (p. 96) | unexpected token after operand: Question |
| `F(A)Z? /s` (p. 96) | unexpected token after operand: LParen |
| `F(A)NZ? /s` (p. 96) | unexpected token after operand: LParen |
| `F(A)SP? /s` (p. 96) | unexpected token after operand: LParen |
| `F(A)SM? /s` (p. 96) | unexpected token after operand: LParen |
| `F(A)SN? /s` (p. 96) | unexpected token after operand: LParen |
| `F(A)PE? /s` (p. 96) | unexpected token after operand: LParen |
| `F(A)PO? /s` (p. 96) | unexpected token after operand: LParen |

**Comparisons to literal operands** (14)

| Form (page) | Error |
|---|---|
| `A>0? /s` (p. 96) | unexpected token after operand: Gt |
| `A<=0? /s` (p. 96) | expected an operand, found Equal |
| `A>128? /s` (p. 97) | unexpected token after operand: Gt |
| `A<=128? /s` (p. 97) | expected an operand, found Equal |
| `A=256? /s` (p. 97) | comparison value 256 out of range (0..=255) |
| `A<256? /s` (p. 97) | comparison value 256 out of range (0..=255) |
| `A>256? /s` (p. 97) | unexpected token after operand: Gt |
| `A/=256? /s` (p. 97) | comparison value 256 out of range (0..=255) |
| `A<=256? /s` (p. 97) | expected an operand, found Equal |
| `A>=256? /s` (p. 97) | comparison value 256 out of range (0..=255) |
| `b/=0? /s` (p. 97) | only A can be compared |
| `(HL)/=0? /s` (p. 98) | only A can be compared |
| `bc=0<A>? /s` (p. 98) | expected '?' |
| `bc/=0<A>? /s` (p. 98) | only A can be compared |

**Register-to-register comparisons** (24)

| Form (page) | Error |
|---|---|
| `b=c<A>? /s` (p. 98) | expected '?' |
| `b<c<A>? /s` (p. 98) | only A can be compared |
| `b>c<A>? /s` (p. 98) | unexpected token after operand: Gt |
| `b/=c<A>? /s` (p. 98) | only A can be compared |
| `b<=c<A>? /s` (p. 98) | only A can be compared |
| `b>=c<A>? /s` (p. 98) | only A can be compared |
| `bc=de<A>? /s` (p. 98) | expected '?' |
| `bc<de<A>? /s` (p. 98) | only A can be compared |
| `bc>de<A>? /s` (p. 98) | unexpected token after operand: Gt |
| `bc/=de<A>? /s` (p. 98) | only A can be compared |
| `bc<=de<A>? /s` (p. 98) | only A can be compared |
| `bc>=de<A>? /s` (p. 98) | only A can be compared |
| `(HL)=c<A>? /s` (p. 99) | expected '?' |
| `(HL)<c<A>? /s` (p. 99) | only A can be compared |
| `(HL)>c<A>? /s` (p. 99) | unexpected token after operand: Gt |
| `(HL)/=c<A>? /s` (p. 99) | only A can be compared |
| `(HL)<=c<A>? /s` (p. 99) | only A can be compared |
| `(HL)>=c<A>? /s` (p. 99) | only A can be compared |
| `b=(HL)<A>? /s` (p. 99) | expected '?' |
| `b<(HL)<A>? /s` (p. 99) | only A can be compared |
| `b>(HL)<A>? /s` (p. 99) | unexpected token after operand: Gt |
| `b/=(HL)<A>? /s` (p. 99) | only A can be compared |
| `b<=(HL)<A>? /s` (p. 99) | only A can be compared |
| `b>=(HL)<A>? /s` (p. 99) | only A can be compared |

### SKIPPED: cannot be instantiated (1 row)

- `/s0-sn(A)` (p. 82): variable-length jump table (n and s0..sn); object code truncated ("...") and cycles "?".

### PASS: same bytes (71 rows)

- **Register-to-register transfers**: `NOT(A):A`; `b:c`; `DE:HL/HL:DE`; `HL:DE/DE:HL`
- **Immediate-operand-to-register transfers**: `0:A`; `n:A`; `n:b`; `nn:de`; `'x':A`; `'x':b`
- **Immediate-operand-to-memory transfers**: `n:(HL)`; `'x':(HL)`
- **Stack operations**: `HL+SP:HL`; `HL:SP`; `nn:SP`; `SP+2:SP`; `SP-4:SP`; `SP+6:SP`; `A:STK`; `BC:STK`; `DE:STK`; `HL:STK`; `HL:STK/STK:HL`; `STK:A`; `STK:BC`; `STK:DE`; `STK:HL`; `STK:HL/HL:STK`
- **Transfers of control**: `/s`; `/HL`; `CALL(s)`; `RTN`; `/(STK)`
- **Logical operations**: `FC,A>*1:A,FC`; `A,FC<*1:FC,A`
- **Incrementing and single-precision addition**: `A+1:A`; `A+n:A`; `A+c:A`; `A+(HL):A`; `A+FC+n:A`; `A+FC+c:A`; `A+FC+(HL):A`; `b+1:b`; `(HL)+1:(HL)`
- **Decrementing and single-precision subtraction**: `A-1:A`; `A-n:A`; `A-c:A`; `A-(HL):A`; `A-FC-n:A`; `A-FC-c:A`; `A-FC-(HL):A`; `b-1:b`; `(HL)-1:(HL)`
- **Double-precision incrementing and decrementing**: `bc+1:bc`; `bc-1:bc`
- **Double-precision addition and subtraction**: `HL+BC:HL`; `HL+DE:HL`; `HL*2:HL`
- **Carry-flag manipulations**: `NOT(FC):FC`; `1:FC`; `0:FC<F>`
- **Input/output instructions**: `1:FI`; `0:FI`; `A:PORT(n)`; `PORT(n):A`; `WAIT`; `PAUSE`
- **Comparisons to literal operands**: `A<0? /s`; `A>=0? /s`; `A=128? /s`; `A/=128? /s`


## Conflicts

Each entry: requirement IDs, what the manual says, what mol80asm does (file/function), impact on existing sources (counts from `srcscan.txt`; "0 uses" means none of the 14 files).

**C 1. Logical operators are swapped** (LOG-1, p. 42; TSV pp. 82-83).
Manual: `**` AND (`A**n:A` = 230 ANI, `A**c:A` = 161 ANA, `A**(HL):A` = 166), `+*` inclusive OR (246 ORI / 177 ORA / 182), `-*` exclusive OR (238 XRI / 169 XRA / 174).
mol80asm: `+*` AND, `-*` OR, `**` XOR. `lexer.rs` `match_operator` (PlusStar, MinusStar, StarStar), `parser.rs` `parse_alu_op` (~924), `ast.rs` `AluOp` doc comments, `isa/encode.rs` `encode_alu` (error texts also name the old spellings, e.g. "`A+*A:A` (ANA A...)").
Impact: 27 statements must be respelled: `+*` to `**` 16 (bios 5, boot 1, bootsector 3, console 3, loader 1, monitor 1, DEMO 1, sample 1), `-*` to `+*` 10 (monitor 6, MTCORE 1, sample 1, melody 2), `**` to `-*` 1 (sample). Tests that use the old spellings (`tests/isa.rs`, `never_emitted.rs`, `codegen.rs`, others) change too. Order of the rewrite matters (swap in one pass).

**C 2. `A=0?` and `A/=0?` compile to `CPI 0`; the manual uses `ORA A`** (FLW-12, p. 58; TSV p. 96 `A=0? /s` = 183 202 *s, `A>0? /s` = 183 194 *s).
Manual: `A=0? stmt` is `0:FC<F> FZ? stmt`, one byte instead of two. `A>0?` is the same as `A/=0?`; `A<=0?` becomes `A<1?`.
mol80asm: `codegen.rs` `compare_bytes` (~666) emits `254 0` (CPI) for any immediate. `A>0?`, `A<=0?` are not parsed (M, FLW-8).
Impact: 2 uses (`cpm/bios.mol` lines 142 and 202); each gets 1 byte shorter and the code after it moves, so the CP/M image changes unless the sources are converted deliberately. `mt/README.md` already notes the CPT code writes `0:FC<F> FZ=1?` instead.

**C 3. `A<128?` and `A>=128?` are sign tests in the manual** (FLW-9, p. 57; TSV p. 97).
Manual: `A<128? /s` = 183 242 *s (`0:FC<F> FSP?`), `A>=128? /s` = 183 250 *s (`FSM?`). Other literals use `A<=>n` and `FC?`/`FNC?`. The manual gives no rule for other n (FLW-8 open question).
mol80asm: `CPI 128` then `JC`/`JNC` (254 128 218 / 210). 0 uses in the sources.

**C 4. Loop-end compound statement is not recognised** (FLW-14, p. 58-59; TSV pp. 86-89; SRC-19; FLW-19).
Manual: `r+1:r r=0? /loop` on one line is `r+1:r FZ? /loop` (e.g. 60 202 *loop), no compare. On separate lines the test compiles to `r+1:r r-1:r FNZ?`-style code (FLW-13/19).
mol80asm: no look-behind. `A+1:A A=0? /X` gives 60 254 0 202 ... (extra `CPI 0`), the `B`/`L`/`(HL)` forms are covered by C 5. 0 uses of the pattern in the sources. Rows: `A+1:A A=0? /loop`, `A+1:A A/=0? /loop`, `b+1:b b=0? /loop`, `A-1:A A=0? /loop`, `A-1:A A/=0? /loop`, `b-1:b b=0? /loop`.

**C 5. Compare with a left operand other than A is compiled as a compare of A** (FLW-10/11/13; TSV pp. 97-99).
`parser.rs` `parse_item`, branch `TokenKind::Equal =>` (~392): after `X=y?` followed by `/target`, `RTN` or `CALL(...)` the item is `CompareJump`/`CompareReturn`/`CompareAction` with `rhs` only; `first` is dropped. `B=0? /X` assembles as `A=0? /X` (254 0 202 ...) with no error. The other comparison operators (`/=`, `<`, `>=`) do check "only A can be compared"; the block form `X=y? ( ... )` also checks (`codegen.rs` `compare_bytes`). 0 uses in the sources (so far harmless), but it silently miscompiles manual code.

**C 6. A bare label means "address" in mol80asm and "memory at the label" in the manual** (LS-1, WM-2, LS-6; TSV pp. 74-76).
Manual: `s:A` = LDA (58 *s), `s:HL` = LHLD (42), `A:s` = STA (50), `HL:s` = SHLD (34); `s:BC`, `s:DE`, `BC:s`, `DE:s` are word macros (WM-2); the address as immediate is `P(s):rr` (LS-6, 1/17/33 *s). An 8-bit register cannot take a label.
mol80asm: `LABEL:rr` is `LXI` (`codegen.rs` `lower_item`, first arm); `(LABEL):A` / `A:(LABEL)` / `(LABEL):HL` / `HL:(LABEL)` is the memory form (`lexer.rs` `memory_operand` -> `AtSym`). `A:LABEL` gives "Unsupported move". `LABEL:A` (8-bit) assembles as `MVI A,0`: `isa/encode.rs` `encode_move` lines 66-72 emit a placeholder 0 for any `Symbol` operand and codegen only patches the register-pair case. No diagnostic.
Impact: 41 `LABEL:rr` uses become `P(LABEL):rr` (bios 3, bootsector 1, console 2, monitor 11, DEMO 10, MTCORE 10, MTSERV 3, melody 1) and 1 `LABEL-n:rr` (MTSERV) becomes `P(LABEL(-n)):rr`; 26 `(LABEL)` uses become `LABEL:A` etc. (DEMO 1, MTCORE 19, MTSERV 6). The README of `mt/` and the old requirements say the bare-label-is-an-address rule was taken from the real listing page `mol80_0001.pdf`. Re-reading that page shows it agrees with the manual: line 15 `SCURSL:A:B 0:A 1:C;` runs from offset 43 to 50 (7 bytes = LDA 3 + MOV 1 + XRA 1 + MVI 2), so `SCURSL:A` is a 3-byte memory load; an 8-bit register cannot take an address. `PBLOCK:HL;` ("Locate the parameter block", 3 bytes) fits LHLD of a pointer word as well as LXI, so it does not support the address reading. Every line's size on the listing (lines 4-33, offsets 0-134) matches the manual's encodings, including `A=0?`/`A/=0?` as `ORA A` (lines 8, 19, 29; confirms C 2) and `A>1?` as `CPI 2` + `JNC` (line 10).

**C 7. `CALL(n)` for n = 0..7 is a restart** (FLW-1; TSV p. 82 `CALL(n)` = 205 n; Part 3 question 1).
Manual: `CALL(n)` "restart by simulating interrupt n"; the appendix prints 205 n with 3 bytes (inconsistent, instruction-set.md d). mol80asm: `codegen.rs` ~434 emits the one-byte RST `0xC7 + 8n` for a literal 0..7; a conditional call with literal 0..7 becomes a conditional `CALL 8n` (`CondCall` arm). `CALL(8)` and above is an absolute call, `CALL(LABEL)` a label call. 0 uses in the sources, so the choice does not affect existing code.

**C 8. `BC:HL/HL:BC` and `HL:BC/BC:HL` use a different sequence** (XFR-8, p. 27; TSV p. 72).
Manual: 197 227 193 (`BC:STK STK:HL/HL:STK STK:BC`, 3 bytes). mol80asm `isa/encode.rs` `encode_exchange` (198): `PUSH B; MOV B,H; MOV C,L; POP H` = 197 68 77 225 (4 bytes). Same effect, different bytes. `BC:DE/DE:BC`, `DE:BC/BC:DE` and the `STK` swaps (except `STK:HL/HL:STK`) are rejected (see M). 0 uses in the sources.

**C 9. `0:FC` is rejected on purpose** (ARI-17, FLG-3; TSV p. 94 `0:FC` = 55 63).
`parser.rs` `fixed_move` (~1052) reports "clearing carry destroys the other flags; write `0:FC<F>`". The manual defines `0:FC` as the macro `1:FC NOT(FC):FC`. 0 uses without `<F>` in the sources.

**C 10. A-with-A operand forms.** (LOG-1, ARI-1, ARI-2, XFR-3.)
Manual: `r` in `A**r:A`, `A+*r:A`, `A-*r:A`, `A+r:A`, `A+FC+r:A` includes A, but `A+A:A` and `HL+HL:HL` "are incorrect" (use `A*2:A`, `HL*2:HL`). The appendix omits the A cases because its prototype `c` never stands for A.
mol80asm: accepts `A+A:A` (135) and `HL+HL:HL` (41) with no diagnostic; rejects `A**A:A`, `A+*A:A`, `A-*A:A`, `A+FC+A:A`, `A-FC-A:A` by design (`encode.rs` ~118-135, `codegen.rs` `CarryAlu`), on the old claim that those opcodes are never used. Accepts `B:B`. 0 uses in the sources. Manual treatment of `A-*A:A` etc. is open (they equal `0:A`, `0:FC<F>`, ...).

**C 11. The `;` rules** (SRC-3, SRC-15, SRC-16, ERR-101, ERR-110).
Manual: every code line ends its statements with exactly one `;`; missing gives E101, a second gives E110. mol80asm: `;` is optional (`lexer.rs` `statement_end`: first `;` outside quotes, else end of line), a second `;` is just comment text. No E101/E110.
Impact (if the manual rule is enforced): 907 code lines have no `;` (bios 238, boot 27, bootsector 30, console 35, loader 47, monitor 479, sample 17, melody 34); 13 label-only lines in `mt/` have no `;` (MTCORE 12, MTSERV 1); 4 comment fields contain a second `;` (DEMO, MTCORE, MTDEFS, MTSERV, one each). The `mt/` files otherwise already follow the manual's layout. Lines starting with `;` and `*` are comment lines in both.

**C 12. Column rules** (SRC-4, SRC-11, SRC-12, SRC-13, SRC-17).
(a) Manual: only a label may start in column 1. mol80asm: any word in column 1 is a label (`lexer.rs` `tokenize_line`, zone 1), so `A:B` in column 1 is silently a label named `A:B` with no code (tested), and `.[ARABIC]` is a label too. (b) Manual: a label ends with a blank; mol80asm also accepts `TOP;`. (c) Manual: labels are letters and digits (E105 otherwise); mol80asm: no check. (d) Manual: comment field starts at column 39 by convention only; mol80asm: a line whose first non-blank is at column 39 or later is a comment (`is_comment_continuation`), so a statement starting there is dropped silently. (e) Manual: nothing past column 75 (80 for `*` lines); mol80asm: no limit, no check. Impact: none of the sources starts a statement in column 1 or at 39+; no code line is longer than 75 columns.

**C 13. Number syntax** (DIR-13, p. 15-16).
Manual: `16.H`, `1001011.B`, hex may start with a letter (`A.H`). mol80asm `lexer.rs` `lex_number` (516) starts a number only at a digit, so `A.H` is an identifier: `TEN==A.H;` gives "undefined equate 'A.H'". It also accepts `3EH` and `1010B` (see E 11). Impact of respelling `3EH`: 28 uses (bios 7, loader 2, monitor 18, melody 1); `1010B` 0 uses.

**C 14. Equates are substituted when unquoted, and are limited** (DIR-11 to DIR-16).
Manual: `NAME==value;` is used only as `"NAME"`; unquoted `NAME` is a label (`CREW:A` loads memory, DIR-15 criterion 1). Substitution is textual (`Unequal==FNZ;` then `"Unequal"?`), expressions are `"(...)"` with `+ - * /` and parentheses, `"CR"` etc. are predefined.
mol80asm: `lexer.rs` ~260 replaces any bare word that names an equate by its numeric value, so an unquoted equate behaves like a quoted one; values are numeric only; `eval_expr` (460) knows `+` and `-` only (`X=="(4+CR*2)"` fails: "invalid operand 'CR*2'"); no standard symbols (`"CR":A` fails with a parse error); equates are collected in a pre-pass, so use before definition works (manual: after). Textual macros (DIR-16) cannot be defined.
Impact: 25 `==` equates (DEMO 12, MTDEFS 13) and 43 quoted uses are numeric and fine. Check unquoted uses of `==` names in `mt/` after conversion.

**C 15. `LOCATION(...)` means ORG in mol80asm** (DIR-23, DIR-24).
Manual: `LOCATION(WORK)`, `LOCATION('name')`, with optional alignment, start a named storage location (zero-initialised, not code). mol80asm: `parser.rs` `parse_paren_directive` (599): `LOCATION(number)` sets the origin (`Item::Org`); `LOCATION(WORK)` and `LOCATION('name')` are rejected ("unsupported LOCATION(...)").
Impact: 13 uses, all absolute origins such as `LOCATION(0F72.H)` (DEMO 1, DEMOVEC 7, MTCORE 2, MTSERV 2, MTVECT 1). The manual has no absolute-origin statement (placement is by the linker, DIR-23/TOOL-1), so these have no direct manual equivalent.

**C 16. Blanks in external names** (DIR-8).
Manual: blanks in an `ENTRY('name')` are discarded; the apostrophes belong to the name. mol80asm keeps blanks: `ENTRY('AB CD')` plus `CALL('ABCD')` gives "undefined label". 3 uses of names with blanks (DEMO, MTCORE, MTSERV, one each); they only work because both sides carry the blank. Whether the CALL side also discards blanks is open (DIR-8).

**C 17. Strings: `'...'` in the manual, `"..."` in mol80asm** (SRC-9, SRC-10, DIR-20, LS-5).
Manual: `'string'` is a literal (several characters, `''` for an apostrophe); `"..."` is a substitution string. mol80asm: `'x'` of one character is a character constant, `'xy'` is an external name (`TokenKind::Ext`) and is rejected as an operand; `DB`/`BYTE` take `"text"` strings, and a double-quoted word that is an equate name is a substitution (lexer, string case). `'AB':DE` is rejected (LS-5). Impact: 11 `DB "string"` uses (bios 2, bootsector 1, console 2, monitor 6).

**C 18. Out-of-range data and immediates** (DIR-18, ERR-104).
Manual: a `B` element above 255 keeps its low 8 bits without error. mol80asm: `DB` and `BYTE` report an error above 255 (BYTE accepts -128..255), `WORD` -32768..65535, `n:A` accepts -128..255 (`encode.rs` `fit_u8`). The manual gives no rule for negative values.

**C 19. Conditional statements may span lines** (FLW-4, SRC-6).
Manual: the whole conditional statement, and a parenthesised group, must be on one line. mol80asm: `parser.rs` `parse_block_body` (860) skips end-of-line tokens inside `( ... )`. 1 use spans lines (`monitor/monitor.mol` 127-130). Also the `lexp? stmt` form is limited to `/target`, `RTN`, `CALL(...)` or a block; a single other statement (`FZ=1? A+1:A`) is rejected (M).

**C 20. Duplicate and undefined labels** (SRC-14, ERR-107, ERR-108).
Manual: E107 ignores the second definition and continues. mol80asm: an error ("duplicate label 'X' (first defined at line 0)", reported at 0:0, so the line numbers are lost: `symbols.rs` ~29 and the span passed from `codegen.rs` pass 1) and no binary. An unknown word where a register is expected becomes "undefined label 'AB'" (`AB:DE`), E108 text but not the manual's "not a valid register" (E111).

**C 21. `FS=1?` / `FS=0?` meaning** (FLW-3 open question, p. 54 against p. 61).
mol80asm: `FS=1?` is `JM` (250), `FS=0?` is `JP` (242) (`isa/table.rs` `cond_jump`), following p. 61 (FS=1 negative). The p. 54 synonym table puts `FS=1?` on the "sign positive" line (`FSP?` = 242). The `mt/` sources (5 uses: MTCORE 4, MTSERV 1) assemble to the bytes of the real CPT disk with mol80asm's reading, which supports p. 61. Not a bug in mol80asm; listed because FLW-3 says to assign no meaning to the archaic FS forms until settled.


## Missing

Manual features mol80asm does not support at all (the instruction-set rows are in the REJECTED list above; the row counts are given where a family maps to rows). Grouped by chapter.

**Source format and module structure (SRC, MOD)**
- M 1. Statement/line diagnostics E101, E110, E103 (invalid character, `/CHAR` table), E105 (invalid label), E122, and the "unbalanced parentheses line is discarded" rule (SRC-6, SRC-7, SRC-13, SRC-15). mol80asm reports only its own texts.
- M 2. Lines `**` (page eject, printed last) and `***` (eject, not printed), line-length limit 75/80, discarded blank lines in the listing (SRC-16, SRC-17). `*` comment lines work; `**`/`***` are treated as plain comments.
- M 3. Listing with symbol table and cross-reference of line numbers, 19-character name column (SRC-18, TOOL-2 criterion 2). Output today is an address + hex dump (`main.rs` `print_hex`).
- M 4. Same-line flag orientation: code for a test depends on whether the flag-setting statement is on the same line (SRC-19, FLW-19).
- M 5. TITLE semantics: the name (blanks kept), default `UNNAMED ROUTINE`, E121 for misplacement, use in `WORK(module)` (MOD-2, DIR-1, DIR-26). `TITLE('...')` is accepted and ignored.
- M 6. Constant/storage rules: constants only in the main location (E118), data areas in the main location need values (E119) (MOD-3).

**Compiler directives (DIR)**
- M 7. `OPTION(olist)` and its keywords ERRORS, STACK, TRACE, NOxxx; the developmental options (DIR-2 to DIR-6). `OPTION(` gives "unexpected token after operand".
- M 8. Internal `label ENTRY;` (DIR-10). External `ENTRY('name')` with blank discarding and the EXTERNAL ADDRESSES list (DIR-8, see also C 16).
- M 9. Integer-expression evaluator for equates and subscripts: `+ - * /`, unary minus, parentheses, `"(...)"` form, `'K'-'A'` (DIR-12, LS-10, LS-11). Today: `+`/`-` in `==` and `PORT(...)` only, and `LABEL+n:rr`.
- M 10. Standard symbols `"CR"`, `"LF"`, `"EX"`, `"LP"`, `"RP"`, `"SC"`, `"ULKB"` (DIR-14).
- M 11. Textual substitution and parameterless macros (`Saveregs==A,BC,DE,HL:STK;`, `Unequal==FNZ;`, multi-statement values in parentheses), E102 for a null substitution (SRC-10, DIR-15, DIR-16).
- M 12. Hex constants beginning with a letter (`A.H`), `'ph'` as a two-byte equate value (DIR-13).
- M 13. Data definitions `label B.n(clist);`, `W.n(...)`, `B(...)`, `W(...)`, `B.n;`, `W.n;`, `B;`, `W;`: length n, replication of the last element, E114, character-string lists with `''`, multi-character strings in W (DIR-17 to DIR-21). mol80asm has `BYTE(...)`/`WORD(...)`/`DB`/`DW`/`DS` instead (E 2, E 3).
- M 14. Pointer data `P(alist)`, `BP(alist)` with `label`, `label(offset)`, `label1-label2`, `'external-name'` (DIR-22).
- M 15. Storage locations: `LOCATION(WORK[,align])`, `LOCATION('name'[,align])`, location numbers, relocation as (location, offset) pairs, alignment, E117 for a repeated name (DIR-23 to DIR-27). See C 15.
- M 16. `FILE('name')` source inclusion from a library, E120 (DIR-28).
- M 17. Conditional compilation: `.[COND]`, `*`/`+` conditions, lone `.` terminator (DIR-29). Such lines become labels in column 1 (C 12).
- M 18. `END;`, E115 for a missing END, source after END ignored (DIR-30). `END` is parsed as an operand and rejected.
- M 19. Errors in the main location insert three zero bytes (DIR-31, ERR-100); `OPTION(ERRORS)` echo of messages after the line.

**Transfers, load and store (XFR, LS, WM)**
- M 20. Register-pair transfers `r:rr`, `rr:r`, `rr1:rr2`, e.g. `DE:HL`, `A:BC`, `BC:C` (XFR-5; rows `b:bc`, `c:bc`, `bc:b`, `bc:d`, `bc:de`; `DE:HL`, `A:BC`, `BC:A` rejected by hand).
- M 21. Work-register lists `<...>` on transfers: `DE:HL<DE>`, `HL:DE<HL>` (one-byte swap), `<A>`, `<A,BC>`, `<HL>`, `<de>` (XFR-6, XFR-7). Today only `<F>` and `<L>` exist, and only for `0:FC<F>` and fields.
- M 22. `°` as NOT sign: `°A:A`, `°FC:FC`, `°FZ?` (XFR-4, ARI-17, FLW-3).
- M 23. Chaining: `A:B:C:D`, `NOT(A):A:L`, `0:A:B:C`, `DE:HL<DE>:BC`, `(HL):A:(DE)`, `s:A:r`, and the comma/arithmetic chains (XFR-9, WM-1, WM-10, STK-7, LOG-9, ARI-12 to ARI-15). Parser: `parse_item` stops at the second `:`.
- M 24. Negative immediates `-n:A`, `-n:b`, `-nn:de`, `-n:(HL)` (LS-9); `n,n:rr` (`m,n:de`, `1,20:BC`) (LS-4); strings as immediates `'AB':DE`, `'x','y':de` (LS-5). Rows rejected: 10.
- M 25. Pointer notation as immediate operand: `P(label):r`, `-P(label):r`, `P(label1-label2):r`, `P(label1,label2):rr`, subscripts `label(n)`, `P(label(offset)):rr`, `P(abs(HL)):rr`, `P(offset(H*)):rr` (LS-6 to LS-8, LS-10, IX-3, IX-7, STK-1, STK-3). `P(` gives "unexpected token after operand: LParen". About 20 rows.
- M 26. Subscripted labels as direct operands: `STRING(8):A`, `ITEM:HL`, `LIST(2)` (WM-10, LS-10).
- M 27. Word loads/stores through BC, DE, HL: `(HL):BC`, `(HL):DE`, `(HL):HL<r>`, `(DE):BC<A>`, `(BC):DE<A,BC>`, `BC:(HL)`, `DE:(HL)`, `HL:(HL)<A>`, `rr:(DE)<A>`, ... and the compound transformation with `HL+1:HL`, `HL+2:HL`, `HL+"THREE":HL` (WM-3 to WM-9; 51 rows in the Memory-to-register and Register-to-memory sections). Also `s:BC`, `s:DE`, `BC:s`, `DE:s` (WM-2).
- M 28. Indexed forms: `offset(HL):r` and `r:offset(HL)` (calls `'XILr'`/`'XISr'` + offset byte), `offset(H*):r<L>`, `n:offset(H*)<L>`, `r:offset(H*)<L>`, archaic `P(offset):A (HL+A):r` (IX-1 to IX-10). 20 rows. mol80asm's `(HL+n)` field forms are the nearest thing (E 9).

**Stack (STK)**
- M 29. `SP:HL` (`0:HL HL+SP:HL`), `P(label):SP`, `P(label(offset)):SP` (STK-1, STK-3). `nn:SP`, `HL:SP`, `HL+SP:HL`, `SP+n:SP`, `SP-n:SP` work.
- M 30. Swaps with the stack: `BC:STK/STK:BC`, `DE:STK/STK:DE`, `STK:BC/BC:STK`, `STK:DE/DE:STK` (STK-6). Only `HL:STK/STK:HL` and `STK:HL/HL:STK` exist. Also `BC:DE/DE:BC`, `DE:BC/BC:DE` (XFR-8).
- M 31. `OPTION(STACK)` depth printing (STK-9, DIR-4).

**Logical and arithmetic (LOG, ARI)**
- M 32. Multi-position shifts `A<*n:A`, `A>*n:A`, `A,FC<*n:FC,A`, `FC,A>*n:A,FC`, n = 2..7 (LOG-4). Only n = 1, as exact token shapes (`parser.rs` `try_rotate`). 6 rows.
- M 33. Divide macros by 2, 4, ..., 128 in all register/pair/work-register variants (LOG-5 to LOG-8). 34 rows, all rejected ("unexpected token after operand: Slash").
- M 34. Multiplication macros `A*m:A`, `A*4:A`, `HL*m:HL` for m > 2 (ARI-6); `A*2:A` itself (ARI-2) is rejected ("only 'HL*2:HL' uses '*'"). 3 rows.
- M 35. General increment/decrement `r1+n:r2`, `r+n:rr`, `rr1+n:rr2`, `A+1:b`, `b+3:b`, `c+1:d`, `(HL)+2:(HL)`, `(HL)+1:c`, `c+n:A`, `(HL)-n:A`, `A+1:bc`, `bc+2:de` ... (ARI-3, ARI-4). mol80asm does `rp+n:rp` for n = 2..16 only for the same pair, and `r+1:r`. About 40 rows.
- M 36. `HL+n:HL<BC>` / `HL-n:HL<DE>` for n >= 4 (ARI-5): not parsed. 4 rows.
- M 37. Sign inversion `-b:A`, `-b:c<A>`, `-bc:de<A>` (ARI-7).
- M 38. Three-register addition and subtraction with `<A>`: `b+c:d<A>`, `b+(HL):(HL)<A>`, `bc+A:de<A>`, `bc-h:de<A>`, `bc-de:hl<A>`, ..., and the A-saving forms `bc+A:de` (ARI-8, ARI-9). About 43 rows.
- M 39. Register-pair additions other than the four machine ones: `BC+DE:DE`, `DE+HL:DE`, `BC+HL:DE`, `DE+BC:HL`, ... (ARI-10, ARI-11). 10 rows rejected; `HL+BC:HL`, `HL+DE:HL` and `HL*2:HL` pass.
- M 40. `FC,FC,FC,FC,FC,FC,FC,FC:A` (SBB A, 159) and `0:FC` (C 9) (ARI-17). `A,FC<*3:FC,A` too (M 32).

**Program flow (FLW)**
- M 41. Modern and transitional flag-test spellings: `FZ?`, `FNZ?`, `FSP?`, `FSM?`, `FSN?`, `FC?`, `FNC?`, `FPE?`, `FPO?`, `FZ/=0?`, `FZ/=1?`, `NOT(FZ)?`, `°FZ?` (FLW-3). Only `Fx=0?`/`Fx=1?` exist. 9 rows, all rejected (`FZ?` and `FC?` with "expected '=' after flag name", the others with "unexpected token after operand: Question").
- M 42. `F(A)Z?`, `FZ(A)?`, `FNZ(A)?`, `°FS(A)?`, `FP(A)E?`, `FS(A)=0?` and their expansion `0:FC<F> FZ? ...`; rejection of `(A)` with carry tests (FLW-6). 7 rows, all rejected.
- M 43. `lexp? stmt` with any single statement or statement list; compound `lexp1? lexp2? stmt`; OR by negation `nexp? /past stmt` (FLW-4, FLW-15, FLW-16). Block form with a flag or `A=r` condition exists.
- M 44. Comparisons `A>n?`, `A<=n?` (the `n+1` transformation), the 256/257 operands, `A>r?`, `A<=r?`, `A>(HL)?` (FLW-8, FLW-9). `A>`: "unexpected token after operand: Gt"; `A<=`: "expected an operand, found Equal"; 256: "comparison value 256 out of range". 10 rows.
- M 45. Register and register-pair comparisons with `<A>`: `b=c<A>?`, `bc<de<A>?`, `(HL)>=c<A>?`, `b/=0<A>?`, `bc=0<A>?`, `b=0? /s` without `<A>` (FLW-10 to FLW-13). 24 register-compare rows and 4 zero-test rows.
- M 46. `/BC`, `/DE` (push + return) (FLW-17), 2 rows. `/HL`, `/(STK)`, `RTN` work.
- M 47. Indexed jump `/label0-labeln(A)` with the `'GNJUMP'` call, the count byte and the address table, E112 (FLW-18). The nearest mol80asm form is `/('name')` jump-table slots (E 8).
- M 48. `PAUSE(n)` (INT-4), 2 rows. `PAUSE`, `WAIT`, `1:FI`, `0:FI`, `PORT(n)` work.

**Tool (TOOL, ERR)**
- M 49. Manual error numbers and texts E101-E122 (ERR-100 to ERR-122; TOOL-3 criterion 1). Diagnostics have file, line, column but own texts; some use Rust debug text (`Unsupported("MOV BC<-B")`, `ImmediateOutOfRange {...}`).
- M 50. Relocatable output: relocations are computed (`--reloc`) but there is no object file, no EXTERNAL ADDRESSES / LOCATIONS lists and a module cannot be assembled alone when it calls an external name that is defined elsewhere ("undefined label ''X''") (TOOL-1, DIR-8, DIR-23).
- M 51. The tests of TOOL-4 and TOOL-6: encodings are in `isa/table.rs` (a table of the plain 8080 opcodes) while the MOL80 macros are code in `parser.rs`, `encode.rs`, `codegen.rs`; there is no data table of MOL80 forms and no test of the 424 rows (`tsvcheck.py` is a first version).
- M 52. Cycle and byte counts per statement (TSV columns, TIM-1/TIM-2): not produced.

## Extensions

What mol80asm supports that the manual does not have. "Uses" are counts in the 14 scanned files.

- **E 1. `ORG addr`** (also `LOCATION(addr)`, C 15). 15 uses of ORG (bios 2, boot 1, bootsector 1, console 1, loader 1, monitor 7, melody 2) + 13 `LOCATION(addr)`. Manual equivalent: none for an absolute origin. The manual places code with the linker (DIR-23, TOOL-1); `LOCATION(name,alignment)` (DIR-24) gives alignment only.
- **E 2. `DB`, `DW`, `DS`.** DB 19 (bios 4, bootsector 1, console 2, monitor 12), DW 10 (bios 5, monitor 4, melody 1), DS 2 (console). Manual equivalent: `B(...)`, `W(...)` in the main location (DIR-17, DIR-18); `DS n` is `label B.n;` in a named location (DIR-17) or, in the main location, `B.n(0)`-style with a constant list (E119 forbids a bare `B.n;` there). Strings: `B('text')`.
- **E 3. `BYTE(...)`, `WORD(...)`.** 43 + 15 uses (DEMO 11, MTCORE 8+1, MTSERV 21+14, MTVECT 3). Manual equivalent: `B(...)`, `W(...)` (DIR-17). Same list syntax apart from strings.
- **E 4. `NAME EQU expr`.** 68 uses (bios 24, boot 7, bootsector 4, console 4, loader 11, monitor 14, melody 4), usable unquoted and before definition. Manual equivalent: `NAME==expr;` used as `"NAME"` (DIR-11). `==` is also supported.
- **E 5. `NAME VAR addr`** with `NAME:A`, `A:NAME`, `NAME:HL`, `HL:NAME` as direct memory access to an absolute address. 20 definitions (bios 12, monitor 8) and the uses counted with E 6. Manual equivalent: none found. Direct addressing takes a label (LS-1); an equate is a textual/numeric substitution, so `"NAME":A` would be an immediate. An absolute address needs a label in a location the linker places at that address (open, DIR-23).
- **E 6. `(NAME)` memory at a label or equate.** 26 uses with a label (DEMO 1, MTCORE 19, MTSERV 6) and 73 direct-to-absolute uses written as VAR names or `(EQUATE)` (bios 26, monitor 29, MTCORE 16, MTSERV 2). Manual equivalent for labels: bare `label:A`, `A:label`, `label:HL`, `HL:label` (LS-1, C 6). For equates: none (see E 5).
- **E 7. `LABEL+n:rr` / `LABEL-n:rr`.** 1 use (MTSERV). Manual equivalent: `P(label(n)):rr` (LS-6, LS-10).
- **E 8. `/('name')` jump-table slot** and `CALL('name')` routed through the slot when one exists. 12 slots (DEMOVEC 1, MTVECT 11); `CALL('name')` 17 uses (DEMO 12, MTSERV 5). Manual equivalent: `CALL('external-name')` is in the manual (FLW-1, DIR-8); the slot has none. A table of addresses of external names is `P('name1','name2')` (DIR-22), which is data, not `JMP` instructions. The user's memory of intra-segment against cross-segment calls (TOOL-1) is the open question behind it.
- **E 9. `(HL+n):r` / `r:(HL+n)` field access.** 14 uses (MTCORE). Without `<L>` it emits `CALL v, n` with v from the CPT run-time vector table 0070H-00A9H (`codegen.rs` `FIELD_VECTORS`); with `<L>` it emits `n:L` + the move through `(HL)`. Manual equivalents: `offset(HL):r` = `CALL('XILr') BP(offset)` and `r:offset(HL)` = `CALL('XISr') BP(offset)` (IX-1, IX-2; 205, address of the library name, offset: the same four bytes if `'XILr'` is bound to the vector); `offset(H*):r<L>` and `r:offset(H*)<L>` (IX-5, IX-6; `46 offset op`) for the `<L>` form.
- **E 10. `ENTRY(n)` writes `JMP handler` into the restart vector at 8n.** 1 use (MTCORE). Manual: `ENTRY(n)` declares an interrupt handler (DIR-9) but names no mechanism (Part 3, DIR-9 question).
- **E 11. Number suffixes `3EH`, `1010B`**, lower-case `.h`/`.b`. 28 uses of `3EH`. Manual equivalent: `3E.H`, `1010.B` (DIR-13).
- **E 12. Lower-case registers, flags and keywords** (`a:b`, `call(x)`; `classify_word` upper-cases). 0 uses. Manual: register names and system labels are upper case (SRC-1, SRC-8), treatment of lower case open.
- **E 13. Comment continuation lines** (a line whose first non-blank is at column 39 or later is a comment). Manual: column 39 is the comment-start convention (SRC-17) only.
- **E 14. Tool options**: `--tokens`, `--ast`, `--reloc`, `--entries`, `--compare image`, multi-file image with file-local labels and shared equates. Manual equivalents: `--asm` is TOOL-2 criterion 3, `--compare` criterion 4, multi-file TOOL-1 criterion 1. The others are conveniences with no manual counterpart.
- **E 15. Leniencies**: multi-line `( ... )` blocks (C 19), conditional `RTN`/`CALL` after `A<x?` etc. (the manual's `lexp? stmt` covers the idea, FLW-4, but not the encoding, Part 3 question 3), `A+A:A`, `HL+HL:HL`, `B:B` (C 10), a missing `;` (C 11), a label without a following blank (C 12), `DS`/`ORG` zero-fill and `--bin` from the lowest address.

The comparison forms `A=n?`, `A/=n?`, `A<n?`, `A>=n?` and `A=r?`, `A<r?` ... are in the manual (FLW-8), so they are not extensions; only the encodings of `n` = 0 and 128 differ (C 2, C 3). `ENTRY('name')`, `CALL('name')`, `TITLE`, `NAME==v`, `PORT(n)`, push/pop lists, `rp+n:rp` and `'c'` constants are also in the manual.

## Existing sources

Counts from `disk/spec/srcscan.txt` (`python disk\spec\srcscan.py > disk\spec\srcscan.txt`). `mt/` files were scanned with `MTDEFS.MOL` prepended so that its equates resolve. `disk/*.MOL` (untracked, differs from `mt/`) was not scanned. `speaker/melody.mol` is also included. The forms that already follow the manual (`NAME==`, `16.H`, `ENTRY('x')`, `A/=n?`, archaic flag tests such as `FZ=0?`, `TITLE`) need no change: 25 `==` equates, 61 `.H` constants, 89 flag tests.

| File (lines) | C 1 logical ops | C 2 `A=0?` | C 6 `LABEL:rr` / `(LABEL)` | C 11 no `;` / second `;` | C 13 `3EH` | Directives to convert | Other |
|---|---|---|---|---|---|---|---|
| `cpm/bios.mol` (310) | 5 `+*` | 2 | 3 / 0 | 238 / 0 | 7 | 24 EQU, 12 VAR, 2 ORG, 4 DB (2 strings), 5 DW | 26 VAR-name memory uses (E 5) |
| `cpm/boot.mol` (61) | 1 `+*` | 0 | 0 / 0 | 27 / 0 | 0 | 7 EQU, 1 ORG | |
| `cpm/bootsector.mol` (52) | 3 `+*` | 0 | 1 / 0 | 30 / 0 | 0 | 4 EQU, 1 ORG, 1 DB (string) | |
| `cpm/console.mol` (65) | 3 `+*` | 0 | 2 / 0 | 35 / 0 | 0 | 4 EQU, 1 ORG, 2 DB (strings), 2 DS | |
| `cpm/loader.mol` (62) | 1 `+*` | 0 | 0 / 0 | 47 / 0 | 2 | 11 EQU, 1 ORG | |
| `monitor/monitor.mol` (653) | 1 `+*`, 6 `-*` | 0 | 11 / 0 | 479 / 0 | 18 | 14 EQU, 8 VAR, 7 ORG, 12 DB (6 strings), 4 DW | 29 VAR-name memory uses; 1 multi-line block (lines 127-130, C 19) |
| `mt/DEMO.MOL` (146) | 1 `+*` | 0 | 10 / 1 | 0 / 1 | 0 | 12 `==` (ok), 11 BYTE, 1 LOCATION(addr), 1 TITLE | 12 `CALL('name')`, 1 `ENTRY('..')`; name with blank 1 |
| `mt/DEMOVEC.MOL` (29) | 0 | 0 | 0 / 0 | 0 / 0 | 0 | 7 LOCATION(addr) | 1 `/('name')` slot |
| `mt/MTCORE.MOL` (370) | 1 `-*` | 0 | 10 / 19 | 12 label-only / 1 | 0 | 2 LOCATION(addr), 8 BYTE, 1 WORD, 1 TITLE | 14 `(HL+n)` fields, 1 `ENTRY(n)`, 7 `ENTRY('..')`, 16 absolute memory uses; name with blank 1; 4 uses of `FS=v?` |
| `mt/MTDEFS.MOL` (46) | 0 | 0 | 0 / 0 | 0 / 1 | 0 | 13 `==` (ok) | |
| `mt/MTSERV.MOL` (148) | 0 | 0 | 3 + 1 offset / 6 | 1 label-only / 1 | 0 | 2 LOCATION(addr), 21 BYTE, 14 WORD, 1 TITLE | 5 `CALL('name')`, 4 `ENTRY('..')`; name with blank 1; 1 use of `FS=v?`, 2 absolute memory uses |
| `mt/MTVECT.MOL` (34) | 0 | 0 | 0 / 0 | 0 / 0 | 0 | 1 LOCATION(addr), 3 BYTE | 11 `/('name')` slots |
| `mol80asm/examples/sample.mol` (32) | 1 `+*`, 1 `-*`, 1 `**` | 0 | 0 / 0 | 17 / 0 | 0 | 4 EQU | 1 block |
| `speaker/melody.mol` (59) | 2 `-*` | 0 | 1 / 0 | 34 / 0 | 1 | 4 EQU, 2 ORG, 1 DW | |
| **Total** | 27 | 2 | 41 + 1 / 26 | 907 + 13 / 4 | 28 | 68 EQU, 20 VAR, 15 ORG, 13 LOCATION(addr), 19 DB, 10 DW, 2 DS, 43 BYTE, 15 WORD | |

Conversion work in order of size: the `;` terminators (920 lines in 10 files, only if E101 is to be enforced), `EQU`/`VAR`/`DB`/`DW`/`DS`/`ORG` (134 statements in the cpm, monitor, sample and melody sources, with the VAR-name memory uses, 73 statements, which have no manual form), `BYTE`/`WORD`/`LOCATION(addr)` (71 statements in `mt/`), `LABEL:rr` and `(LABEL)` (68 statements), logical operators (27), `3EH` constants (28), `A=0?` (2, changes bytes), `(HL+n)` (14), `/('name')` (12). The `mt/` re-creation must keep matching the CPT disk byte for byte (`mt/README.md`, TOOL-1 criterion 3), so conversions there are respellings only.

## Not determined

- The real listing page `mol80_0001.pdf` was re-read after this analysis: its byte offsets agree with the manual on C 2 and C 6 (see C 6). It can serve as a size-only test (33 lines, 134 bytes).
- `A-*A:A`, `A**A:A`, `A+*A:A`, `A+FC+A:A`: the manual text includes A in `r` while the appendix omits the rows; which encodings are intended is open (C 10).
- FS synonym direction (C 21), the byte order of `(BC):DE<A,BC>`, the encoding of `lexp? stmt` when `stmt` is not a jump, compare operands 256/257, `DEC(A):A` object code and the `'GNJUMP'` details are open in the manual itself (Part 3 questions 2 to 4, 10 to 12). `A<=0?`/`A>0?` bytes could not be checked (no TSV row for `A>n?` with other n).
- The row counts of the Missing families are read from the REJECTED list and rounded where a family spans sections ("about").
- Cycle counts, `*end` in `bc=de<A>? /s`, and E-message text were not compared.
- The conflict count assumes the manual's p. 61 reading of FS, which makes C 21 informational.

## Suggested order of work

1. Settle the Part 3 decisions that block encodings: C 6 (what a bare label means), C 7 (`CALL(n)`), the FS reading (C 21), and what replaces `ORG`, `VAR` and absolute `(EQUATE)` memory (E 1, E 5).
2. Make the encoding table data-driven and run all 424 rows as tests (TOOL-4, TOOL-6) starting from `tsvcheck.py`; fix the 28 FAIL rows (C 1 to C 8) first, since they change bytes.
3. Source format: `;` rules, column rules, number syntax, strings, quoted equates and the expression evaluator (C 11 to C 14, M 1, M 9, M 10, M 12).
4. Directive layer: B/W/P/BP, LOCATION, ENTRY forms, END, OPTION, TITLE (M 5 to M 19), then the relocatable output and the listing (M 3, M 50).
5. Instruction families by size of use in the manual: pair transfers and work registers, chaining, pointer notation, flag-test spellings and compares, word macros, indexed forms, three-register arithmetic, divides (M 20 to M 48).
6. Convert the existing sources (table above) once the new forms exist; keep the `mt/` image byte-identical, and re-run `--compare`.
7. Replace the old tests that encode the swapped logical operators and the other conflicts.
