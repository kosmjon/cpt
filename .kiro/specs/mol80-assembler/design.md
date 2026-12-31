# MOL80 Assembler — Design

## Context

`mol80asm` compiles MOL/8080 as the 1980 manual defines it (`MOL80Manual_0001.pdf`,
transcribed in `manual/`, requirements in `requirements.md`) and links the modules into a
memory image. Where the manual is silent or contradicts itself, the decisions at the end of
`requirements.md` (Part 3, "Decisions") apply.

## Pipeline

```
source text ──► source.rs ──► syntax.rs ──► gen.rs ──► module.rs ──► object.rs / link.rs ──► image
   lines         fields,        one           code         labels,       relocatable       placed,
                 equates,       statement     for one      locations,    object file       resolved
                 FILE, .[COND]  → Stmt        line         data, errors  (text)            bytes
```

| File | Does |
|---|---|
| `source.rs` | Splits a line into label, statement field and comment (`;` rules, E101, E110, E105); `*`, `**`, `***` and `;` comment lines; quotation-mark substitution and `==` equates (textual, evaluated `"(...)"`, standard symbols); words, `lexp?` prefixes and `( ... )` groups; conditional-compilation conditions; the `/FILE` source library. |
| `chars.rs` | The /CHAR character set (p. 8). |
| `syntax.rs` | Tokens and the parse of one statement into `Stmt`: transfer chains `x:y:z` of `Elem`s (operand, operators `+ - ** +* -* <* >* / *`, comma lists, `<work>` lists), swaps `x:y/y:x`, jumps, `CALL`, verbs, data `B W P BP` (with `.n`), directives; flag tests (all three spellings, `(A)`, `°`, `NOT`) and comparisons. Link-time values are `Val`: a constant plus labels and external names. |
| `gen.rs` | Code for executable statements. Basic instructions are encoded directly. A macro is expanded the way the manual prints it, as MOL text compiled again (`"B:A A+C:A A:D"`), so each expansion can be read against the manual's "Expansions" column. The same-line transformations (word load/store plus increment, WM-6; loop-end tests, FLW-14) work on the parsed statements of one line. Conditionals with a non-jump statement jump past it on the inverted test (decision Q3); tests needing two conditions use internal labels `%n`. |
| `module.rs` | The line loop of one module: pending labels, the main location and named locations (`WORK`, `'name'`, `'DUMMY'` offsets), data definitions with replication and E114, `ENTRY` forms, `TITLE`, `OPTION(ERRORS, STACK)`, `FILE` insertion, `END`; error recovery (three PAUSE bytes for an error in the main location, DIR-31); label differences and DUMMY offsets folded to constants; the listing with symbol table, external addresses and locations. |
| `object.rs` | The relocatable object as text (decision Q6: the manual names its parts, not its layout). |
| `link.rs` | Places main locations (by `MODULE` directive or one after another), shares named locations by name, aligns them, binds external names (module `ENTRY`s and `EXTERNAL` directives), writes `JMP handler` at 8n for `ENTRY(n)`, and checks overlaps. |
| `asm.rs` | The linked program as Intel 8080 assembly (TOOL-2, criterion 3). |
| `main.rs` | The command line (`--link --lib --cond --list --obj --bin --compare --entries --map --asm`). |

## Testing

- `tests/instruction_set.rs`: every row of `instruction-set.tsv` (the appendix, 424 forms)
  compiled and compared with its object code. `CALL(n)` follows decision Q1.
- `tests/listing_page.rs`: the real listing `mol80_0001.pdf`; each of its 30 code lines starts
  at the printed offset.
- `tests/manual_examples.rs`: the chapters' Examples/Expansions tables (each statement compiles
  like its expansion), the equate, data, FILE and conditional-compilation examples, and the
  line rules and error numbers.
- The repo's MOL sources build to the bytes they had before the rebuild, `mt/` matches the CPT
  program disk, and `--asm` output reassembled by `cpm/tools/asm80.py` gives the same image.

## Trade-offs

- Encodings are Rust code in `gen.rs`, organised by the manual's chapters, not a data table;
  the instruction-set test is the reviewable check against the appendix (TOOL-4 criterion 1 is
  met only in that sense).
- Messages report the source line, not a column.
