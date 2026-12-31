# The MOL80 manual, transcribed

A text transcription of `../MOL80Manual_0001.pdf`, the MOL/8080 developer's manual ("A Machine
Oriented Language for the 8080 Microcomputer"). The PDF is a scan with no text layer: 104 pages
at 300 dpi.

Each file covers a range of PDF pages, with a `## PDF page N (manual page X)` heading per page.
**PDF page = manual page + 4** (PDF 5 is manual page 1; PDF 1–4 are the title page and the table
of contents).

| File | PDF pages | Manual pages |
|---|---|---|
| [pdf-001-013.md](pdf-001-013.md) | 1–13 | title, contents, 1–9 |
| [pdf-014-026.md](pdf-014-026.md) | 14–26 | 10–22 |
| [pdf-027-039.md](pdf-027-039.md) | 27–39 | 23–35 |
| [pdf-040-052.md](pdf-040-052.md) | 40–52 | 36–48 |
| [pdf-053-065.md](pdf-053-065.md) | 53–65 | 49–61 |
| [pdf-066-078.md](pdf-066-078.md) | 66–78 | 62–74 |
| [pdf-079-091.md](pdf-079-091.md) | 79–91 | 75–87 |
| [pdf-092-104.md](pdf-092-104.md) | 92–104 | 88–100 |

## Contents, by manual page

| Chapter | Sections | Manual page | File |
|---|---|---|---|
| Introduction | | 1 | 001-013 |
| Computer overview | registers, main storage, stack pointer, input/output, two's complement | 4 | 001-013 |
| Source program format | parentheses, character set, literal strings, substitution strings, labels, comments, column layout | 7 | 001-013 |
| Module structure | statement sequence, module header, routine headers | 10 | 014-026 |
| Compiler directives | TITLE, OPTION, ENTRY, equates, data definitions, pointer definitions, LOCATION, conditional compilation, including external files | 12 | 014-026 |
| | END statement | 23 | 027-039 |
| Executable statements | transfer statements | 24 | 027-039 |
| Register transfer instructions | work registers, swaps between register pairs, chained transfers | 26 | 027-039 |
| Load and store instructions | immediate operands | 29 | 027-039 |
| Word-oriented load and store macros | direct and indirect addressing, compound statements, chaining memory transfers | 32 | 027-039 |
| Indexed load and store macros | general indexing (35); aligned storage areas (36) | 35 | 027-039, 040-052 |
| Stack operations | swaps with the top of the stack, chained stack transfers, looking back into the stack | 38 | 040-052 |
| Logical operations | basic logical operations, shift macros, divide macros, chained logical operations | 42 | 040-052 |
| Arithmetic instructions | basic operations, increment and decrement macros, with a work register, addition and subtraction macros | 46 | 040-052 |
| | chained arithmetic operations, decimal adjust, carry flag manipulations | 50 | 053-065 |
| Program flow: jumps, calls and returns | basic instructions, conditional statements, testing the accumulator, comparisons (basic, between registers, to zero, at ends of loops), compound conditional statements, macros for unconditional jumps | 53 | 053-065 |
| Interrupt handling | | 61 | 053-065 |
| Appendix: condition flags | summary by instruction type, caveat | 61 | 053-065, 066-078 |
| Appendix: signed versus unsigned arithmetic | | 65 | 066-078 |
| Appendix: instruction timing | | 67 | 066-078 |
| Appendix: error messages | E101–E122 | 68 | 066-078 |
| Appendix: machine oriented language instruction set | every statement with cycles, bytes, decimal object code and its expansion | 71 | 066-078, 079-091, 092-104 |
| Appendix: CPT-8000 character set | byte classes, ASCII control codes | 100 | 092-104 |

## Conventions of the transcription

- Program text is in code blocks, character for character. Column alignment in listings and
  tables was reconstructed by eye and is approximate.
- `°` is the degree sign, the manual's NOT sign (`°A:A`, `°FC:FC`, `°FZ?`, manual page 26). The
  scan prints it as a small round raised dot. `*` is the asterisk, which prints as a small
  pointed raised star. These two were checked against the scan at full resolution.
- The font leaves a gap after every colon. Inside MOL statements that gap is not a space:
  `A:B`, not `A: B`.
- Underlined placeholders (r, rr, n, label, stmt…) are written plain, and subscripts as plain
  digits (r1, rr2).
- The original's typos are kept, sometimes marked `[sic]`. `[?]` marks a doubtful reading,
  `[handwritten: …]` a pen mark on the scan.

Transcribed and then proofread page by page against the scan. The page images used are
extracted from the PDF into `disk/manual/` (gitignored), which can be regenerated.
