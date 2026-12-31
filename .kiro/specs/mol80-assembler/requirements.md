# MOL80 Assembler — Requirements

`mol80asm` assembles MOL80 (MOL/8080), the machine-oriented language CPT Corporation wrote its
word-processor software in, to Intel 8080 machine code. These requirements are taken from the
language's own manual, so that `mol80asm` accepts what the manual describes and generates the
code the manual says it generates.

## Sources

- **The manual**, "A Machine Oriented Language for the 8080 Microcomputer"
  (`MOL80Manual_0001.pdf`, a 104-page scan), transcribed in [manual/](manual/README.md).
  **Page numbers in this document are the manual's own** (PDF page = manual page + 4).
- **The instruction-set appendix** (manual pp. 71-99) as a table:
  [instruction-set.tsv](instruction-set.tsv), one row per listed statement with its cycles,
  bytes, decimal object code and expansion, and its notes and checks in
  [instruction-set.md](instruction-set.md). It is normative for the encoding: every row is a test
  case (TOOL-6).
- Secondary evidence, where the manual is silent: one page of a real CPT listing
  (`mol80_0001.pdf`), the instruction scans (`mol80-alphabetical.jpeg`, `mol80-by-number.jpeg`),
  the user's notes ([notes.md](notes.md)), and CPT code from the program disks (see `mt/` and
  `.kiro/specs/cpt8000-emulator/program-disk.md`). Requirements say when they rest on these.

## How to read a requirement

Each requirement has an ID (`SRC-3`, `FLW-12`, ...) and the manual pages it comes from, then:
- **Rule**: what the manual says, stated precisely.
- **Forms**: the syntax, as the manual writes it. Placeholders are written plain: `r` (a register
  B-L or A), `rr` (a register pair), `n` (a number), `s` or `label` (a label), `stmt` (a
  statement) and so on, as each requirement or [instruction-set.md](instruction-set.md) defines.
- **Generated code**: expansions in basic MOL statements and decimal object code, as printed.
- **Acceptance criteria**: testable WHEN/THEN SHALL statements, with the manual's examples.
- **Errors**: the manual's error messages (E101-E122, see ERR-100 onwards) that apply.
- **Open questions**: what the manual leaves unclear or contradicts. Nothing here is invented:
  where the manual is silent, the requirement says so instead of guessing. The questions that
  block implementation are collected in Part 3.

Notation: `°` is the degree sign, the manual's NOT sign (`°A:A`, `°FC?`). `*` is the asterisk.
The logical operators are `**` AND, `+*` inclusive OR, `-*` exclusive OR (manual p. 42). MOL
statements contain no blanks (`A:B`).

ID prefixes:

| Prefix | Area | Manual pages |
|---|---|---|
| SRC | Source program format, computer overview | 1-9 |
| MOD | Module structure | 10-11 |
| DIR | Compiler directives | 12-23 |
| XFR | Executable statements, register transfers | 24-28 |
| LS | Load and store, immediate operands | 29-31 |
| WM | Word-oriented load and store macros | 32-34 |
| IX | Indexed load and store macros | 35-37 |
| STK | Stack operations | 38-41 |
| LOG | Logical operations, shifts, divides | 42-45 |
| ARI | Arithmetic | 46-52 |
| FLW | Program flow: jumps, calls, returns, conditional statements | 53-60 |
| INT | Interrupt handling, I/O | 61 |
| FLG | Condition flags; signed and unsigned arithmetic | 61-66 |
| TIM | Instruction timing | 67, 71 |
| ERR | Error messages | 68-70 |
| CHR | CPT-8000 character set | 100 |
| TOOL | The tool itself (not from the manual) | |

# Part 1. The language

### Notes on: source format, module structure, compiler directives (manual pp. 1-23)


Conventions: "manual p. N" is the printed manual page (PDF page = N + 4). Error numbers come from the appendix ERROR MESSAGES (manual pp. 68-70). `°` is the NOT sign, `*` the asterisk. MOL statements contain no blanks.

Background (manual pp. 1-3, context only, no requirements): MOL/8080 is implemented in a macro processor (Stage2) using templates. Its generated machine code is "a series of decimal constants", so the object format is decimal. Assignment statements have the form `x:y` ("x to y"). A compound statement such as `(BC):A:(DE)` is identical to the pair `(BC):A A:(DE)`. Conditionals have the form `c? s`, where s is a single statement or a sequence of statements enclosed in parentheses. These forms are specified in later chapters.

### Computer overview (manual pp. 4-6)

#### SRC-1: Register names (manual p. 4)
**Rule.** The seven registers are named by the single letters A, B, C, D, E, H, L. A is the 8-bit accumulator. B, C, D, E, H, L are the six other 8-bit general registers. Registers pair as BC, DE, HL. "Register names and system-defined labels are always in upper case" (p. 8). Registers are stacked and unstacked only as pairs. When A is stacked or unstacked, it is paired with a flag byte that holds five condition flags and three unused bit positions.
**Acceptance criteria.**
1. WHEN a statement names a register as A, B, C, D, E, H or L THEN the assembler SHALL accept it as that register.
2. WHEN a register pair is named BC, DE or HL THEN the assembler SHALL accept it as the 16-bit pair.
**Errors.** E111 "In the statement xxx, xxxxxx is not a valid register. Register A has been used." E106 "xxx is not a valid operand. HL has been substituted." (Which statements trigger which is defined in the executable-statement chapters.)
**Open questions.**
- What does the assembler do with a lower-case letter where a register is expected (for example `b`)? The manual says register names are always upper case (p. 8) but does not say how a lower-case name is treated. (The lower-case `b` and `bc` in the instruction-set appendix, p. 71, are documentation prototypes, not source syntax.)
- The overview lists "four condition flags" (p. 4) and then says the flag byte holds "five condition flags" (p. 4). Which is correct? The flag appendix defines the flags; later chapters use flag names such as FC, FZ, FNZ, FI.

#### SRC-2: Address space and number ranges (manual pp. 5-6)
**Rule.** Main storage is 65,536 bytes, addresses 0 through 65535. A byte is an unsigned number 0 to 255. A word is an unsigned number (or address) 0 to 65535. Comparisons treat all numbers as unsigned. A pair of adjacent bytes is stored with the low-order byte first, then the high-order byte ("the low-order byte [shall] precede the high-order byte in memory"). Stacked items have their bytes inverted in the same way. There are 256 input and 256 output devices, each with a port address 0 to 255.
**Acceptance criteria.**
1. WHEN a 16-bit value is stored in two adjacent bytes (for example a W data item, DIR-17) THEN the assembler SHALL place the low-order byte first and the high-order byte second.
**Open questions.**
- Does a W data item (p. 17) use this byte order? The manual states the order for memory words generally (p. 5) but does not mention W definitions.
- What happens when a W element exceeds 65535? (Only the B truncation rule is stated, see DIR-18.)
- How is a negative integer value (unary minus is legal in an integer-expr) stored as a byte or word? The manual does not say.

### Source program format (manual pp. 7-9)

#### SRC-3: Statements per line and statement separators (manual p. 7)
**Rule.** Many statements may appear on one line. A semicolon terminates the series of statements and introduces the comment field. Statements in a line are separated by blanks. One blank is customary. "In a few special compound forms, only one blank is permitted." For the conditional form `c? s`, one or more blanks may be coded before and after the question mark, although the custom is one blank after and none before. Statements execute left to right (p. 1).
**Acceptance criteria.**
1. WHEN a line contains several statements separated by one blank THEN the assembler SHALL process them left to right as separate statements. Example (p. 1): `LOOP  (BC):A:(DE) BC+1:BC DE+2:DE;` has three statements.
2. WHEN a conditional statement has one or more blanks before and/or after `?` THEN the assembler SHALL accept it.
**Open questions.**
- Which "special compound forms" permit only one blank? The manual does not name them.
- May more than one blank separate two ordinary statements? The manual says only that one blank is customary.

#### SRC-4: Statements must not start in column one, nor continue (manual p. 7)
**Rule.** "A statement cannot begin in column one." "A statement cannot be continued from one line to the next." "Only a label can begin in column one" (p. 7), apart from comment lines (SRC-16) and conditional-compilation lines (DIR-29), which the manual defines by their first character.
**Acceptance criteria.**
1. WHEN a line begins with a label in column 1 THEN the assembler SHALL treat that token as a label (SRC-11 to SRC-13).
**Open questions.**
- What does the assembler do when a statement begins in column 1? The manual gives no error number and no behaviour.
- What does the assembler do with a statement that is continued onto the next line? The manual says it cannot be, and gives no diagnostic.

#### SRC-5: No blanks within a statement (manual p. 7)
**Rule.** "Blanks are not permitted within an individual statement except as part of a literal string."
**Acceptance criteria.**
1. WHEN a blank occurs inside `'...'` THEN the assembler SHALL keep it as part of the string. Example (p. 12): `TITLE('GN MESSAGE HANDLER');`.
**Open questions.**
- What does the assembler do when a blank appears inside a statement outside a literal string? The manual says it is not permitted and names no error. (Because blanks also separate statements, SRC-3, the blank might simply split the statement in two.)
- May blanks appear inside a substitution string `"..."`? The manual allows blanks in the right-hand side of an equate only when the whole string is parenthesised (DIR-16) and says nothing else about blanks in quotation marks.

#### SRC-6: Parentheses must balance on each line and statement (manual p. 7)
**Rule.** "No source line can contain unbalanced parentheses; this applies also to all comments and to individual statements." Unbalanced lines and statements are "discarded and not seen in their proper place in the compiled output" (they appear at the end of the program listing). A series of statements enclosed in parentheses must be on one line.
**Acceptance criteria.**
1. WHEN a line has equal numbers of `(` and `)` THEN the assembler SHALL process it normally.
2. WHEN a source line, including its comment, has unbalanced parentheses THEN the assembler SHALL NOT compile that line in its place.
3. WHEN an individual statement has unbalanced parentheses THEN the assembler SHALL NOT compile that statement in its place.
4. WHEN a parenthesised statement group spans two lines THEN the assembler SHALL NOT compile it.
**Errors.** None numbered. No E1nn covers this.
**Open questions.**
- The manual calls this a defect of Stage2. Must the new assembler reproduce the "seen at the end of the listing" behaviour, or may it reject such a line with a diagnostic (and if so, which error number)?

#### SRC-7: Character set for source (manual pp. 7-8)
**Rule.** A character is valid in MOL source only if the CPT 8000 can represent it in one byte. A character is valid in a character constant only if a /CHAR template defines it. The /CHAR lines "can be changed in order to change the set of allowable character constants, as long as no characters are defined that require non-escape characters to represent them". The table currently defines:

```
/CHAR 32( )
/CHAR 34("#$%&')
/CHAR 42(*+,-./)
/CHAR 48(0123456789:;<=>?@)
/CHAR 65(ABCDEFGHIJKLMNOPQRSTUVWXYZ)
/CHAR 91([1/4]3/4¢°)
/CHAR 97(abcdefghijklmnopqrstuvwxyz)
/CHAR 124(1/2)
```

Each line gives a start code, then the characters in consecutive codes. The transcription notes that the `/CHAR 34` line is partly smudged (third and fourth characters read as `$` and `%`) and that the `/CHAR 91` line holds the glyphs `[`, the fraction 1/4, `]`, the fraction 3/4, a cent sign and a degree-like raised dot.
**Generated code.** Codes derived from the table: space=32; `"`=34, `#`=35, `$`=36, `%`=37, `&`=38, `'`=39; `*`=42, `+`=43, `,`=44, `-`=45, `.`=46, `/`=47; `0`-`9`=48-57, `:`=58, `;`=59, `<`=60, `=`=61, `>`=62, `?`=63, `@`=64; `A`-`Z`=65-90; `a`-`z`=97-122. If each glyph on the `/CHAR 91` line is one code, then `[`=91, 1/4=92, `]`=93, 3/4=94, cent=95, degree=96; and the `/CHAR 124` glyph is code 124. These last assignments depend on the transcription's glyph reading.
**Acceptance criteria.**
1. WHEN a character constant is `'A'` THEN its value SHALL be 65 (p. 15).
2. WHEN a character constant is `'K'` THEN its value SHALL be 75 (`'K'-'A'` is `75-65`, p. 16).
3. WHEN a character constant is `'x'` THEN its value SHALL be 120 (p. 16).
4. WHEN a string is `'ph'` THEN its bytes SHALL be 112,104 (p. 16).
5. WHEN a character that is not defined in the /CHAR table appears in a character constant THEN the assembler SHALL report E103 "Character 'xxx' is not valid. A blank has been substituted." (E103's action text is "Use a standard MOL symbol for the character, or specify its value in decimal".)
**Errors.** E103.
**Open questions.**
- Is the /CHAR table fixed in the new assembler, or must it be configurable? The manual says only that the template lines can be changed.
- Are `!` (33), `(` (40), `)` (41) and `_` (95) invalid because they are absent from the table? The manual's list of invalid characters (p. 18, DIR-20) also names `;`, which the table does define as code 59. Why is `;` invalid? (Compare SRC-9: Stage2 treats `;` as a delimiter.)
- Is the cent sign at code 95 the same character as the `_` that p. 18 gives as `"ULKB"` = 95? The two readings (table position and standard symbol) both assign 95 and the manual does not reconcile them.
- How is the `/CHAR 124` glyph (1/2) used in source? The manual does not say.

#### SRC-8: Lower-case letters (manual p. 8)
**Rule.** Lower-case letters are allowed in comments and in literals. Labels invented by the programmer may contain lower-case characters, but the convention is upper case only. Register names and system-defined labels are always upper case.
**Acceptance criteria.**
1. WHEN a comment or literal contains lower-case letters THEN the assembler SHALL accept them.
2. WHEN a programmer-invented label contains lower-case letters THEN the assembler SHALL accept it.
**Open questions.**
- Is label lookup case-sensitive (are `Loop` and `LOOP` the same label)? The manual does not say.

#### SRC-9: Literal strings (manual p. 8)
**Rule.** A literal string is delimited by apostrophes: `'string'`. Literals declare module names, file names and external entry points, and define the contents of memory. "Except when they are used as immediate operands, literals must be enclosed in parentheses as well." An apostrophe inside a literal is written by doubling it. "A literal string cannot contain a semicolon or an unbalanced parenthesis" because Stage2 treats such characters as delimiters even inside a literal, so "the string cannot be handled correctly".
**Forms.**
```
'string'
```
**Acceptance criteria.**
1. WHEN a literal contains `''` THEN the assembler SHALL treat it as one apostrophe character. Example (p. 18): `MSG3   B('The command needs a closing ''',"RP",'''.');` yields the text `The command needs a closing '`, then 41 (`)`), then `'.`.
2. WHEN a literal is used in a directive such as `TITLE('GN MESSAGE HANDLER');` THEN it SHALL appear inside parentheses.
**Open questions.**
- Must the new assembler accept `;` or unbalanced parentheses inside a literal, or keep the Stage2 limitation? The manual says only that they cannot be handled correctly and that `"SC"`, `"LP"`, `"RP"` must be used (p. 18).
- Balanced parentheses in a literal: p. 8 forbids only unbalanced ones, but the example `MSG4` on p. 18 says "Balanced parentheses are still unacceptable", and `(` and `)` are absent from the /CHAR table. Are balanced parentheses in a literal an error?

#### SRC-10: Substitution strings (manual p. 8)
**Rule.** A substitution string is delimited by quotation marks: `"string"`. It is used chiefly to specify labels equated to numeric values, but can also specify labels that stand for almost any text (see DIR-11 to DIR-16).
**Forms.**
```
"string"
```
**Acceptance criteria.**
1. WHEN `"CR":A` is coded and CR is equated to 13 THEN the assembler SHALL treat it as `13:A` (p. 16: "Enter the value of "CR" into A").
**Errors.** E102 "The substitution string "xxx" is null. The literal 1 has been substituted." Its action text, "Correct the spelling or supply an equate statement", ties it to a quoted symbol with no equate (DIR-15). E108 (SRC-14) is the unquoted case.

#### SRC-11: Which statements may carry a label (manual p. 8)
**Rule.** "Any statement that causes code to be generated or storage to be allocated may have a label." A label may stand alone on a line, in which case it applies to the next statement that generates code or allocates storage. A LOCATION statement permits no label (DIR-24) and END permits no label or comment (DIR-30). For TITLE, external ENTRY, equate and the data-definition forms the manual says "there should be no label" (TITLE, external ENTRY, equate) or marks the label optional (B, W, P, BP).
**Acceptance criteria.**
1. WHEN a label is on a line with a code-generating or storage-allocating statement THEN the label SHALL denote the location number and relative address of the first byte generated or allocated (p. 19).
2. WHEN a label is alone on a line (followed by a blank and optionally `;`) THEN the label SHALL denote the address of the next code-generating or storage-allocating statement.
**Open questions.**
- What does the assembler do with a label on TITLE, OPTION, FILE, interrupt ENTRY, external ENTRY or an equate? The manual says "there should be no label" for some of these, shows an empty label column for the others, and gives no error number.
- What does the assembler do with a label on LOCATION or END, which the manual forbids? No error number is given.

#### SRC-12: Label placement and terminating blank (manual p. 8)
**Rule.** "Labels always begin in column one and must be followed by at least one blank even if what follows the blank is not a statement but simply a semicolon."
**Acceptance criteria.**
1. WHEN a line starts in column 1 with `TOP ;` THEN the assembler SHALL define label TOP.
2. WHEN a label in column 1 is followed by a blank and a statement THEN the assembler SHALL define the label and process the statement.
**Open questions.**
- What does the assembler do with a label that is not followed by a blank (for example `TOP;`)? The manual says a blank is required and gives no error.

#### SRC-13: Label syntax and length (manual pp. 8-9)
**Rule.** A label "should begin with a letter and may consist of any number of alphanumeric characters". Length is "in theory limited only by the length of the line". By convention labels are at most six characters so that statements can begin in column 8. A longer label may be placed alone on its own line to keep the alignment.
**Acceptance criteria.**
1. WHEN a label starts with a letter and has only letters and digits THEN the assembler SHALL accept it.
2. WHEN a label contains a special character THEN the assembler SHALL report E105 "xxx is not a valid label." (E105's action text is "Remove any special characters from the label".)
3. WHEN a label is longer than 6 characters THEN the assembler SHALL still accept it (the six-character limit is a convention).
**Errors.** E105.
**Open questions.**
- Is "should begin with a letter" a requirement? May a label begin with a digit? (The equate chapter, p. 15, repeats the rule for equated symbols, yet its examples `$MASK`, `L(P1)` and `Letter#X` on p. 16 do not begin with a letter or are not alphanumeric.)
- Is there a maximum label length that the object format or symbol table imposes? The manual gives 19 characters only as the width of the symbol-table column (SRC-18).

#### SRC-14: Duplicate and undefined labels (manual pp. 68-69, error appendix)
**Rule.** A second definition of a label is ignored. A reference to a name that is not defined as a label is an error.
**Acceptance criteria.**
1. WHEN a label is defined twice THEN the assembler SHALL report E107 "The label xxx has already been defined. This attempted definition has been ignored." and ignore the second definition.
2. WHEN an unquoted operand names a label that is never defined THEN the assembler SHALL report E108 "xxx has not been defined as a label." (Its action text: "If a string or value substitution was intended, supply quotation marks around the symbol.")
**Errors.** E107, E108.
**Open questions.**
- What operand value does the assembler emit after E108? The message states no substitution.

#### SRC-15: Comment field (manual p. 9)
**Rule.** "All the characters to the right of the semicolon" are a comment. "There must be a semicolon following the last statement on each line, and it must be the only semicolon on that line, including the comment field."
**Acceptance criteria.**
1. WHEN a code line has statements followed by `;` and text THEN the assembler SHALL ignore the text after the `;`.
2. WHEN a code line has no semicolon THEN the assembler SHALL report E101 "The original line contained no ending semicolon. A semicolon has been supplied." (Its action text: "Place a semicolon after the last statement on the line".)
3. WHEN a code line has more than one semicolon THEN the assembler SHALL report E110 "The line contains more than one semicolon. Any characters to the right of position nn have been ignored."
**Errors.** E101, E110.
**Open questions.**
- Which column does "position nn" in E110 refer to? The manual does not define it (for example the second semicolon or the first character ignored).
- When a line has no semicolon, how does the assembler decide where the statements end and a comment would start, in order to supply the semicolon? The manual says only that one has been supplied.

#### SRC-16: Comment lines (manual p. 9)
**Rule.**
- A line whose first character is `*` is a comment line. It can contain semicolons in later positions.
- A line starting with `;` is also a comment line, "except that lines that begin with asterisks can contain semicolons in later positions".
- A line beginning with `**` (it begins with an asterisk, so it is also a comment line) causes a page eject and "is printed as the last line of the current page".
- A line beginning with `***` causes a page eject and "does not appear at all in the output listing".
- Lines that are completely blank are discarded and "not seen by the Stage2 templates or in the compiler's output".
**Acceptance criteria.**
1. WHEN a line is `*--- End of external files.` (p. 22) THEN the assembler SHALL treat it as a comment.
2. WHEN a line begins with `*` and contains `;` later THEN the assembler SHALL treat the whole line as a comment.
3. WHEN a line begins with `**` THEN the listing SHALL print the line as the last line of the current page and eject the page.
4. WHEN a line begins with `***` THEN the listing SHALL eject the page and SHALL NOT print the line.
5. WHEN a line is completely blank THEN the assembler SHALL discard it, and it SHALL NOT appear in the listing.
**Open questions.**
- What does the assembler do with a line that begins with `;` and contains a second `;`? The manual says the comment line cannot contain later semicolons (implying E110, SRC-15) but does not tie an error number to this case.
- Is a line of only blanks "completely blank"?
- Do discarded blank lines count in the listing's line numbers?

#### SRC-17: Column layout and line-length limit (manual p. 9)
**Rule.** By convention statements begin in column 8 and comments on the same line begin in column 39. "In a line of code, neither code nor comments can extend past column 75." Lines that begin with an asterisk may extend to column 80.
**Acceptance criteria.**
1. WHEN a code line has characters only in columns 1-75 THEN the assembler SHALL accept it.
2. WHEN a line starting with `*` has up to 80 columns THEN the assembler SHALL accept it.
3. WHEN statements begin in a column other than 8 (but not 1) THEN the assembler SHALL accept them (column 8 is a convention).
**Open questions.**
- What does the assembler do with a code line that extends past column 75 (truncate, reject, ignore columns 76-80)? The manual says it cannot, and names no error.
- What does the assembler do with an asterisk line past column 80?
- Are tab characters allowed? The manual does not mention them.

#### SRC-18: Symbol-table layout (manual p. 9)
**Rule.** The symbol table printed at the end of a compilation shows, for each label, the line numbers where it is referenced. There is room for a label of up to 19 characters (including the apostrophes, when the label is an external name). A longer label is printed on a line of its own.
**Acceptance criteria.**
1. WHEN a compilation completes THEN the listing SHALL include a symbol table listing each label with the line numbers where it is referenced.
2. WHEN a label or external name is longer than 19 characters (apostrophes included) THEN the assembler SHALL print it on a line of its own.
**Open questions.**
- Must the new assembler produce this listing at all, and in what column format and sort order? The manual does not specify either.

#### SRC-19: Flag-setting statements and line orientation (manual p. 2)
**Rule.** "In order to generate the most compact machine code" from `L-1:L L/=0? /LOOP`, the `L/=0?` test "must immediately follow the L-1:L statement on the same line". "If the two statements are on separate lines, the L/=0? test generates additional code to increment and then decrement L just to make sure the proper internal flag is set." The manual says this follows from the line-oriented design of the language.
**Generated code.** Same line: the test uses the flags set by the preceding statement. Separate lines: the test is preceded by code that increments and decrements L.
**Acceptance criteria.**
1. WHEN `L-1:L` and `L/=0? /LOOP` are on the same line, in that order, THEN the assembler SHALL generate no additional flag-setting code for the test.
2. WHEN `L-1:L` and `L/=0? /LOOP` are on separate lines THEN the assembler SHALL generate additional code that increments and then decrements L before the test.
**Open questions.**
- Which statement pairs, other than `L-1:L` followed by a test on L, rely on flags from the previous statement on the same line? The manual gives only this example here (later chapters define the rest).
- What are the exact bytes of the extra increment-and-decrement code? Not given on this page.

### Module structure (manual pp. 10-11)

#### MOD-1: Module composition (manual p. 10)
**Rule.** A module usually has one or more external routines (each with its own external entry point), a variable number of internal routines (with internal entry points), and a data section located after the last executable statement. A module "typically contains fewer than 200 lines, exclusive of comments" (a guideline, not a limit).
**Acceptance criteria.**
1. WHEN a module has more than 200 lines THEN the assembler SHALL still accept it (the figure describes typical modules).
**Open questions.**
- Is an executable statement after the data section an error? The manual does not say. (Constants must come before the first LOCATION statement, MOD-3.)

#### MOD-2: Statement order and TITLE placement (manual pp. 10, 12)
**Rule.** A module begins with an introductory comment. "Customarily" a TITLE statement follows, which "must appear before any statements that generate code". TITLE and global equate statements make up the prolog. The body is one or more routines, each with its own header comment. At the end, after all routines, storage areas are defined using LOCATION statements. ENTRY generates no code (p. 14). On p. 12 TITLE "should be the first non-comment statement".
**Acceptance criteria.**
1. WHEN TITLE appears after a code-generating statement THEN the assembler SHALL report E121 "The TITLE statement is incorrectly placed. The statement has been ignored."
2. WHEN TITLE appears before any code-generating statement THEN the assembler SHALL accept it.
**Errors.** E121.
**Open questions.**
- Does OPTION count as a statement that generates code? The manual does not say. (ENTRY and equates generate none, p. 14 and p. 15.)
- Is an equate before TITLE legal? Page 12 says TITLE "should be the first non-comment statement", and "must" appears only for code-generating statements.

#### MOD-3: Constants versus zero-initialised storage (manual pp. 10, 17)
**Rule.** Areas defined with LOCATION statements are initialised to zero by the loader, so "it is illegal to attempt to describe the contents of these locations at compile time". "Any data constants must occur before the first LOCATION statement, where they are considered to be part of the program's object code." Constants "cannot be specified anywhere but in the main location" (p. 17).
**Acceptance criteria.**
1. WHEN a data definition with a constant list (`B(...)`, `W(...)`, `B.n(...)`, `W.n(...)`) occurs outside the main location THEN the assembler SHALL report E118 "Constants can be used only in the main location. The constants have been discarded."
2. WHEN a data definition without a constant list occurs in the main location THEN the assembler SHALL report E119 "The contents of data areas in the main location must be specified. Values of zero have been inserted."
**Errors.** E118, E119.
**Open questions.**
- How does E119 apply to `CLOSE  B.0;` in the main location (p. 18 example)? See DIR-17.
- After E118, is the storage still allocated? The message says only that the constants are discarded.

#### MOD-4: Recommended module outline (manual pp. 10-11)
**Rule.** The outline (written as prose, without statement-terminating semicolons) is: prolog (module header comment, module title, option selections, equate statements for global parameters); routine 1, the external routine (routine header, equate statements for local parameters, entry declaration `ENTRY('external-name').`, body, constants local to the routine); routine 2, the internal routine (same, except that the entry declaration has the form `label  ENTRY.`); global constants; storage area definition (locations shared with other modules via FILE, `LOCATION(WORK)`, optional dummy work areas `LOCATION('DUMMY')` "defining offsets, or displacements, rather than full addresses"); epilog (author/date comment, change records, and the END statement "without any label or comment"). The statement forms are those of the syntax boxes (DIR-8, DIR-10), which end with `;`.
**Acceptance criteria.**
1. WHEN a module follows this outline THEN the assembler SHALL accept it without error.
**Open questions.**
- Does the assembler treat the name `DUMMY` in `LOCATION('DUMMY')` specially? The directive section gives it no special treatment, and the outline calls only for "offsets, or displacements, rather than full addresses".
- The outline is a convention. Which ordering rules does the assembler enforce beyond MOD-2, MOD-3 and DIR-1? None is stated.

#### MOD-5: Module header and routine headers (manual p. 11)
**Rule.** Every module begins with an introductory comment. Every routine begins with its own comment giving its purpose and its precise entry and exit conditions. These are documentation conventions.
**Acceptance criteria.** None. No assembler behaviour is specified.
**Open questions.**
- Should the assembler check for the comments? The manual does not say so.

### Compiler directives (manual pp. 12-23)

#### DIR-1: TITLE statement (manual p. 12)
**Rule.** The TITLE statement names the module. It should be the first non-comment statement and must precede any code-generating statement. "There should be no label on a TITLE statement." The module name is used as part of the page header of the symbol table, the decimal object program, and the error summary (if any). The name of the decimal object program becomes part of the output from the linker and the cross-reference program. A module without TITLE is named `UNNAMED ROUTINE`. The name may contain blanks, which are retained. By convention the name starts with a two-letter prefix followed by a blank.
**Forms.**
```
TITLE('module name');
```
`module name` is the text of a literal string.
**Generated code.** None. The name appears in page headers and in the object program's name.
**Acceptance criteria.**
1. WHEN `TITLE('GN MESSAGE HANDLER');` is the first statement THEN the module name SHALL be `GN MESSAGE HANDLER` (blanks kept).
2. WHEN there is no TITLE THEN the module name SHALL be `UNNAMED ROUTINE`.
3. WHEN TITLE follows a code-generating statement THEN the assembler SHALL report E121 and ignore the statement.
4. WHEN these names are given THEN each SHALL be accepted as written: `'GN MESSAGE HANDLER'`, `'MT STORAGE ALLOCATOR'`, `'IO BUFFERED PRINT DRIVER'`, `'IR DISK DRIVER START'`, `'CT INPUT/OUTPUT'`.
**Errors.** E121.
**Open questions.**
- Is a second TITLE statement an error?
- What is the maximum length of the name?
- What does the assembler do with a label on TITLE? The manual says there "should be no label".

#### DIR-2: OPTION statement and keyword syntax (manual pp. 12-13)
**Rule.** OPTION selects features that give debugging output during program development. The olist is a list of option keywords. Each keyword selects an option. The same keyword prefixed by `NO` deselects it.
**Forms.**
```
OPTION(olist);
```
`olist` is option keywords separated by commas (the manual's examples show commas without blanks).
**Acceptance criteria.**
1. WHEN `OPTION(ERRORS,STACK);` is coded THEN ERRORS and STACK SHALL be selected.
2. WHEN `OPTION(NOSTACK);` is coded THEN STACK SHALL be deselected.
**Open questions.**
- What does the assembler do with an unknown keyword? No error number is tied to OPTION (E122 "The notation xxxxxx is not valid and has been ignored" is the only generic candidate).
- What is the initial state of each option?

#### DIR-3: OPTION ERRORS (manual pp. 13, 68)
**Rule.** ERRORS: "List errors during compilation as well as at the end of the compilation." Per the error appendix, with ERRORS selected, any error detected before the END statement causes a copy of the message to be printed just after the offending line. Without it, messages appear at the end of the program listing.
**Acceptance criteria.**
1. WHEN ERRORS is selected and an error is detected before END THEN the listing SHALL print the message directly after the offending line and also at the end of the listing.
2. WHEN ERRORS is not selected THEN messages SHALL appear only at the end of the listing.

#### DIR-4: OPTION STACK (manual p. 13)
**Rule.** STACK: list the stack depth, in bytes, to the right of the line number, location number and relative address.
**Acceptance criteria.**
1. WHEN STACK is selected THEN each listing line SHALL show the stack depth in bytes to the right of the line number, location number and relative address.
**Open questions.**
- Which statements change the stack depth, and what are the format and width of the figure? The stack-operation chapter (p. 38) and the listing format are not on these pages.

#### DIR-5: OPTION TRACE (manual p. 13)
**Rule.** TRACE: call the `'MT TRACE'` routine at every external entry point. `'MT TRACE'` stores coded trace information in a circular buffer. The manual calls the routine "obsolescent" and says the meaning of the keyword "may change".
**Acceptance criteria.**
1. WHEN TRACE is selected and an external ENTRY is compiled THEN the assembler SHALL generate a call to `'MT TRACE'` at that entry point.
**Open questions.**
- What is the generated call sequence, and what "coded trace information" does it pass?
- Is `'MT TRACE'` added to the EXTERNAL ADDRESSES list?
- Do interrupt entries (`ENTRY(n)`) count as external entry points for TRACE?

#### DIR-6: Developmental-only options (manual p. 13)
**Rule.** DEBUG, DISASSEMBLE, LIST, RECORD, ETRACE and GTRACE exist only in the uncompressed, developmental form of the templates and "are not available when using the standard compressed form". DEBUG: for each source line that generates code, construct strings containing the cycles used, the bytes used, and the decimal contents of those bytes in relocatable form. DISASSEMBLE: if DEBUG is on, construct strings with the generated code as basic MOL instructions. LIST: if DEBUG is on, insert the strings in the compilation listing (with the disassembly if DISASSEMBLE is on). RECORD: if DEBUG is on, write the strings to the library file area (with the disassembly if DISASSEMBLE is on). ETRACE: template traceback whenever an error occurs during code generation. GTRACE: template traceback whenever any code is generated (select it for one or two source lines, then deselect with NOGTRACE).
**Acceptance criteria.** None. The manual specifies no behaviour for the standard form.
**Open questions.**
- Does the new assembler implement any of these keywords? ETRACE and GTRACE refer to template internals.
- What does the assembler do when one of these keywords appears in OPTION?

#### DIR-7: ENTRY statement overview (manual p. 14)
**Rule.** ENTRY has three formats: external, interrupt, internal. The choice depends on whether the entry point must be known outside the module and whether the routine is an interrupt handler. "A routine should have only one entry point. However, multiple entry points are possible, since no code is generated." (Handwritten marks `*` and `?` appear on the scan next to these sentences.)
**Generated code.** None.
**Acceptance criteria.**
1. WHEN an ENTRY statement is compiled THEN the assembler SHALL emit no bytes.
2. WHEN a routine has two ENTRY statements THEN the assembler SHALL accept both.

#### DIR-8: External entry point (manual p. 14)
**Rule.** Entry points referenced by other modules must be declared as external entry points. "There should be no label on an external entry declaration." The external-name appears in the list of EXTERNAL ADDRESSES in the decimal object program, which the linker uses to determine the modules required for a program or segment. Blanks in the name "have no meaning because they are immediately discarded". "The apostrophes are part of the name and must be included in all CALL statements." An external-name cannot be used as the target of a jump.
**Forms.**
```
ENTRY('external-name');
```
`external-name` is the text of a literal string.
**Generated code.** None (DIR-7).
**Acceptance criteria.**
1. WHEN `ENTRY('external-name');` is coded THEN the assembler SHALL record the name with its blanks discarded and its apostrophes retained in the EXTERNAL ADDRESSES list.
2. WHEN a CALL statement names an external entry THEN the name SHALL include its apostrophes.
**Open questions.**
- What does the assembler do with a jump to an external-name? The manual says it cannot be used and gives no error number.
- Are blanks also discarded in names that reference an external entry (a CALL operand, or a `P('...')` element, DIR-22)? The manual says they are discarded in the ENTRY name only.
- What address is recorded for the entry point? The manual does not say, though the entry appears in a routine's code.
- May the same external name be declared twice?
- What does the assembler do with a label on an external ENTRY?

#### DIR-9: Interrupt entry point (manual p. 14)
**Rule.** An interrupt handler is a special kind of external routine, "not called by name but rather associated with a particular interrupt address". It begins with `ENTRY(n);`. The syntax is analogous to the external form, with the name replaced by a number n representing the interrupt slot. The slot number ranges from 0 to 7, and the interrupt address is the slot number multiplied by 8. The syntax box shows an empty label field.
**Forms.**
```
ENTRY(n);
```
**Acceptance criteria.**
1. WHEN `ENTRY(0);` is coded THEN the interrupt address SHALL be 0.
2. WHEN `ENTRY(3);` is coded THEN the interrupt address SHALL be 24.
3. WHEN `ENTRY(7);` is coded THEN the interrupt address SHALL be 56.
**Open questions.**
- How does the handler's code get placed at address n*8? The manual describes no mechanism (assembler, linker or loader).
- What does the assembler do when n is outside 0 to 7? No error number is given.
- May n be an equated symbol or expression?

#### DIR-10: Internal entry point (manual p. 14)
**Rule.** Entry points referenced only from within the same module may be declared as internal entry points, "although the external form is also valid for such cases". "The label is required and must conform to the same rules as any other label. It should be referenced only by CALL statements; it should not be used as the target of a jump."
**Forms.**
```
label ENTRY;
```
**Generated code.** None (DIR-7).
**Acceptance criteria.**
1. WHEN `SUB1   ENTRY;` is coded THEN the assembler SHALL define SUB1 at the current address and emit no code.
2. WHEN the label of an internal ENTRY breaks the label rules THEN the assembler SHALL report E105.
**Errors.** E105.
**Open questions.**
- What does the assembler do with `ENTRY;` that has no label? The manual says the label is required and gives no error.
- What does the assembler do with a jump to an internal entry label? The manual says it should not be used as a jump target.

#### DIR-11: Equate statement, syntax of the symbol (manual pp. 15-16)
**Rule.** An equate establishes a correspondence between a symbolic name and an integer value. The symbol "can be referred to at any point in the module after it is defined". All references must be enclosed in quotation marks. "There should be no label." The syntax rules for a label apply to an equated symbol: "It should begin with a letter and may consist of any number of alphanumeric characters". However (p. 16) lower-case letters, number signs, dollar signs and parentheses can be used in equate symbols, and "most special characters are illegal on the left side of the `==` sign".
**Forms.**
```
symbol==integer-expr;
```
**Acceptance criteria.**
1. WHEN `TEN==10;` is coded THEN `"TEN"` SHALL later substitute to `10`.
2. WHEN `Letter#X=='x';` is coded THEN `TABLE("Letter#X"):A` SHALL become `TABLE(120):A`.
3. WHEN `$MASK==11111110.B;` is coded THEN `A**"$MASK":A` SHALL become `A**254:A`.
4. WHEN `L(P1)==P(ENDP1-P1);` is coded THEN `"L(P1)":A` SHALL become `P(ENDP1-P1):A`.
**Open questions.**
- Which special characters are legal on the left of `==`? The manual says "most" are illegal and shows letters, digits, `#`, `$`, `(`, `)`.
- What happens when a quoted symbol is referenced before its equate statement? The manual says only that a symbol can be referred to after it is defined (an undefined reference is DIR-15).
- What happens when the same symbol is equated twice?
- What does the assembler do with a label on an equate statement?

#### DIR-12: Integer expressions (manual pp. 15-16)
**Rule.** integer-expr is a simple integer constant, or integer constants related by `+`, `-`, `*`, `/`; a unary minus is also permitted. Parentheses may group subexpressions to any depth. `*` and `/` have the highest binding power, `+` and `-` the lowest. "Whenever an arithmetic operator (other than a unary minus sign) is used, the entire expression must be enclosed in parentheses and then in quotation marks." Stage2 evaluates the expression, so symbols inside the parentheses must not carry quotation marks of their own.
**Acceptance criteria.**
1. WHEN `THIRTY=="(4+CR*2)";` is coded (CR=13) THEN `"THIRTY"` SHALL substitute to `30`.
2. WHEN `FIVE=="((CR-2)/2)";` is coded THEN `"FIVE"` SHALL substitute to `5`.
3. WHEN `TEN=="('K'-'A')";` is coded THEN `"TEN"` SHALL substitute to `10`.
4. WHEN `TWELVE=="(CR-2/2)";` is coded THEN `"TWELVE"` SHALL substitute to `12` (division before subtraction).
**Open questions.**
- What does a division with a negative or non-exact quotient yield? (`(13-2)/2` gives 5, so a positive inexact quotient is truncated; negative operands are not shown.)
- What are the evaluation rules for operators of equal binding power (`10-2-3`) and for intermediate results out of range? The manual refers only to "Stage2's rules for expression evaluation" and "the usual hierarchy".
- What does division by zero yield?

#### DIR-13: Integer constant forms (manual p. 15)
**Rule.** Each integer constant is one of: a decimal number (`9999`), a hexadecimal number written `digits.H` (`16.H`, same as 22), a binary number written `digits.B` (`1001011.B`, same as 75), a single ASCII character in apostrophes (`'A'`, same as 65), or a previously equated symbol in quotation marks (`"CR"`, same as 13). A hexadecimal constant may begin with a letter (`A.H`, p. 16).
**Acceptance criteria.**
1. WHEN `16.H` is coded THEN its value SHALL be 22.
2. WHEN `1001011.B` is coded THEN its value SHALL be 75.
3. WHEN `'A'` is coded THEN its value SHALL be 65.
4. WHEN `"CR"` is coded THEN its value SHALL be 13.
5. WHEN `TEN==A.H;` is coded THEN `"TEN"` SHALL substitute to `10`.
6. WHEN `TEN==1010.B;` is coded THEN `"TEN"` SHALL substitute to `10`.
7. WHEN `$MASK==11111110.B;` is coded THEN `"$MASK"` SHALL have the value 254.
8. WHEN `Letter#X=='x';` is coded THEN `"Letter#X"` SHALL substitute to `120`. WHEN `Diphthong=='ph';` is coded THEN `"Diphthong":DE` SHALL become `112,104:DE`.
**Open questions.**
- Are lower-case hexadecimal digits and lower-case `.h`/`.b` accepted? Are octal constants accepted? The manual does not say.
- The rule defines `'A'` as a single character, yet `Diphthong=='ph';` equates a two-character string. Is a multi-character string a valid integer constant? The substitution `112,104` is only meaningful where a byte list is accepted.

#### DIR-14: Standard symbols (manual p. 15)
**Rule.** The compiler predefines "standard symbols" as if they had been equated: CR is 13 (p. 15), LF is 10 (`TEN=="LF";`, p. 16), and "EX" 33, "LP" 40, "RP" 41, "SC" 59, "ULKB" 95 (p. 18). They can be used in any module if enclosed in quotation marks. Their definitions are at the end of the compilation templates (appendix STANDARD SYMBOL DEFINITIONS, not on these pages). Some are defined only when performing a conditional compilation, and some may change in value if a conditional compilation is done.
**Acceptance criteria.**
1. WHEN `"CR"` is used without an equate THEN its value SHALL be 13.
2. WHEN `TEN=="LF";` is coded THEN `"TEN"` SHALL substitute to `10`.
3. WHEN `"EX"`, `"LP"`, `"RP"`, `"SC"` or `"ULKB"` is used THEN its value SHALL be 33, 40, 41, 59 or 95 respectively.
**Open questions.**
- What is the full list of standard symbols, and which depend on conditional compilation? Not on pp. 1-23.

#### DIR-15: Quotation-mark substitution, and undefined symbols (manual pp. 16-17)
**Rule.** A symbol enclosed merely in quotation marks is replaced by the character string to which it was equated. A symbol enclosed first in parentheses and then in quotation marks (`"(...)"`) has its string evaluated (by Stage2) and the resulting decimal number replaces the symbol. "If an undefined symbol is referenced, an error message is issued and the value 1 is substituted" (E102, SRC-10). Inside `"(...)"`, a symbol with its own quotation marks is taken literally as a name (with the quotes in it) and "unless "CR" has appeared on the left-hand side of an equate statement, its value is zero". Quotation marks are required to simplify and speed up Stage2 processing and to help the reader distinguish equated symbols from labels.
**Acceptance criteria.**
1. WHEN `"CR":A` and `CREW:A` are coded THEN the first SHALL put the value of CR into A and the second SHALL load the contents of CREW into A.
2. WHEN `Unequal==FNZ;` and `"Unequal"? /RETRY` are coded THEN the line SHALL become `FNZ? /RETRY`.
3. WHEN `Diphthong=='ph';` and `"Diphthong":DE` are coded THEN the result SHALL be `112,104:DE`.
4. WHEN `THIRTY==(4+"CR"*2);` (no outer quotes) and `"THIRTY"` are coded THEN the substitution SHALL be the text `(4+13*2)`.
5. WHEN `FIVE==("CR"-2)/2;` and `"FIVE"` are coded THEN the substitution SHALL be the text `(13/2)/2`.
6. WHEN `TEN=='K'-'A';` and `"TEN"` are coded THEN the substitution SHALL be the text `75-65`.
7. WHEN `THIRTY=="(4+"CR"*2)";` and `"THIRTY"` are coded THEN the result SHALL be `2` (as the manual states).
8. WHEN `FIVE=="(("CR"-2)/2)";` and `"FIVE"` are coded THEN the result SHALL be `-1`.
9. WHEN an undefined symbol is referenced in quotation marks THEN the assembler SHALL report E102 and substitute 1.
10. WHEN an operand is not in quotation marks THEN it SHALL be treated as a label (E108 if it is not defined).
**Errors.** E102.
**Open questions.**
- Items 4 to 6 and 7 to 8 are the manual's own "pitfalls": "no error messages would be generated" and the substitutions "are not useable in any ordinary MOL statement". Must the new assembler reproduce these substitutions, or diagnose them? If it diagnoses, which error number applies?
- In item 7, treating `"CR"` as a symbol of value zero gives `(4+0*2)` = 4, but the manual states the result 2. How is 2 obtained? (Item 8 is consistent with zero: `((0-2)/2)` = -1.)

#### DIR-16: Equates as parameterless macros (manual p. 17)
**Rule.** "Equate statements can be used to define simple macros without parameters. If the right-hand string contains any blanks separating multiple statements, the entire string must be enclosed in parentheses." A macro is used by coding its name with the usual enclosing quotation marks. The manual says the examples "are not offered as models to be copied"; the standard statement `BC/2:BC<A>` is preferable to `"Halve(BC)"`.
**Forms.**
```
Saveregs==A,BC,DE,HL:STK;
Loadregs==STK:HL,DE,BC,A;
Halve(BC)==(0:FC<F> B:A FC,A>*1:A,FC A:B C:A FC,A>*1:A,FC A:C);
```
**Acceptance criteria.**
1. WHEN `Saveregs==A,BC,DE,HL:STK;` is defined and `"Saveregs"` is coded THEN the assembler SHALL compile `A,BC,DE,HL:STK`.
2. WHEN `Loadregs==STK:HL,DE,BC,A;` is defined and `"Loadregs"` is coded THEN the assembler SHALL compile `STK:HL,DE,BC,A`.
3. WHEN `Halve(BC)==(0:FC<F> B:A FC,A>*1:A,FC A:B C:A FC,A>*1:A,FC A:C);` is defined and `"Halve(BC)"` is coded THEN the assembler SHALL compile the statements in the parentheses in sequence.
**Open questions.**
- Are the surrounding parentheses of a multi-statement macro removed on substitution? The manual does not say.

#### DIR-17: Data definition, general (manual pp. 17-18)
**Rule.** There are two data types: bytes (statements begin with B) and words (begin with W). Constants cannot be specified anywhere but the main location (the location that contains the program's code). Storage areas filled with zeros at initialisation must be declared in the named locations that follow the main location. The label is optional.
**Forms.** Main location:
```
label B.n(clist);     The length is determined by n.
label W.n(clist);
label B(clist);       The length is determined by clist.
label W(clist);
```
All other locations:
```
label B.n;            The length is n.
label W.n;
label B;              The length is 1.
label W;
```
`n` is the length (its type is not stated). `clist` is a list of constants (DIR-18).
**Generated code.** B emits one byte per element and W one word per element (a word is a 16-bit value, p. 6; byte order SRC-2).
**Acceptance criteria.**
1. WHEN `SERIES B(1,3,6,10);` is in the main location THEN the object bytes SHALL be 1,3,6,10.
2. WHEN `B.n;`, `W.n;`, `B;` or `W;` is in a location other than the main location THEN the assembler SHALL allocate n bytes or n words (1 byte or 1 word when n is absent), initialised to zero by the loader.
3. WHEN `CLOSE  B.0;` follows `SESAME B.3('ABC');` THEN the label CLOSE SHALL be the address following SESAME's bytes (the manual: "This merely marks the end of SESAME").
**Errors.** E118, E119 (MOD-3).
**Open questions.**
- Is `CLOSE  B.0;` legal in the main location? The manual's own example shows it there with no constant list, while E119 says data areas in the main location must be specified.

#### DIR-18: Constant list syntax (manual pp. 17-18)
**Rule.** A clist is a list of constants assigned successive addresses in memory, separated by commas. "Each list element can have any of the forms given for an integer-expr" (DIR-12, DIR-13; an expression with an operator is written `"(...)"`). "There must be no spaces between the list elements, only commas." One or more character strings can appear in a list along with numeric constants and integer expressions. "If a list element in a B statement has a value greater than 255, only the eight low-order bits of the value are used, and no error message is given."
**Acceptance criteria.**
1. WHEN `B(1,3,6,10);` is coded THEN four bytes SHALL be allocated.
2. WHEN a B element is 256 THEN the byte SHALL be 0 and no error SHALL be reported.
3. WHEN a B element is 511 THEN the byte SHALL be 255 and no error SHALL be reported.
**Open questions.**
- What happens when a W element exceeds 65535?
- What happens when a B element is negative?
- What does the assembler do with spaces between list elements? The manual forbids them and gives no error.

#### DIR-19: Length n versus list length (manual p. 18)
**Rule.** If both n and clist are given: if the constant list is too long, n is ignored and a warning message is issued. If the list is too short, the last byte (in B) or the last word (in W) is replicated in all the remaining bytes or words, which makes it possible to initialise an area with a single clist element.
**Acceptance criteria.**
1. WHEN `MSG2   B.10("CR");` is coded THEN the assembler SHALL generate 10 bytes of 13 ("This line specifies 10 carriage returns").
2. WHEN `SESAME B.3('ABC');` is coded THEN the assembler SHALL generate the bytes 65,66,67 ("The 3 is redundant here").
3. WHEN `MIX    W.5(0,'XY',"(CR*256+LF)");` is coded THEN the assembler SHALL generate 5 words, the 3rd of which (3338, that is 13*256+10) is replicated in the 4th and 5th words.
4. WHEN the clist is longer than n THEN the assembler SHALL ignore n, allocate the full list, and report E114 "The specified data length of xx is less than the actual data length of nn. The specified length has been ignored."
**Errors.** E114 (the manual calls this a "warning message" on p. 18; its action text says "delete the length specification to avoid the error message").
**Open questions.**
- What word value does a two-character string such as `'XY'` give in a W list? The manual says only that the 3rd word is the replicated one.
- When the last element of a B list is a multi-character string, is the replicated "last byte" the string's last character?
- Does E114 count as an error for the exit status and for DIR-31?

#### DIR-20: Character strings in constant lists (manual p. 18)
**Rule.** A series of ASCII character constants is normally combined into one string enclosed in one pair of apostrophes. Some characters must be specified by standard symbol or number because "the compiler does not allow them to be used to represent themselves in a character string":

```
Invalid         Valid alternatives

'!'             "EX"        33
'('             "LP"        40
')'             "RP"        41
';'             "SC"        59
'_'             "ULKB"      95
```

**Acceptance criteria.**
1. WHEN `MSG1   B("CR",'This is a header with a ');` is coded THEN the bytes SHALL be 13 followed by the codes of `This is a header with a ` (with the trailing blank).
2. WHEN `       B('blank line both before and after.',"CR","CR");` is coded THEN the bytes SHALL be the codes of the string followed by 13,13.
3. WHEN `MSG3   B('The command needs a closing ''',"RP",'''.');` is coded THEN the bytes SHALL be the codes of `The command needs a closing '`, then 41, then the codes of `'.`.
4. WHEN `MSG4   B("LP",'Balanced parentheses are still unacceptable.',"RP");` is coded THEN the bytes SHALL be 40, the codes of the text, then 41.
5. WHEN `MSG5   B('Watch out',"EX");` is coded THEN the bytes SHALL be the codes of `Watch out` followed by 33.
6. WHEN one of the five invalid characters appears in a string THEN the assembler SHALL NOT accept it as itself.
**Open questions.**
- Which diagnostic applies to the five invalid characters? E103 "Character 'xxx' is not valid" fits (its action: "Use a standard MOL symbol for the character, or specify its value in decimal") but the manual does not name it here.
- Why is `;` invalid when the /CHAR table defines it (SRC-7)?

#### DIR-21: Data definition examples (manual p. 18)
**Rule.** Collected examples (see DIR-17, DIR-19, DIR-20 for details).
**Acceptance criteria.**
1. WHEN `SESAME B.3('ABC');` is followed by `CLOSE  B.0;` THEN SESAME SHALL be 3 bytes (65,66,67) and CLOSE SHALL label the byte after.
2. WHEN `SERIES B(1,3,6,10);` is coded THEN the bytes SHALL be 1,3,6,10.
**Open questions.**
- See DIR-17 on `CLOSE  B.0;` and E119.

#### DIR-22: Pointer definitions P and BP (manual p. 19)
**Rule.** `P(alist)` and `BP(alist)` specify that the contents of a word (P, "pointer") or a byte (BP, "byte pointer") represent an address rather than a numeric value. P defines one word for each alist element, BP one byte for each. "These statements cannot be used anywhere but in location 0." "There is no optional length specifier." The label is optional. Each alist is a list of addresses in memory separated by commas.
**Forms.**
```
label P(alist);       One word for each alist element.
label BP(alist);      One byte for each alist element.
```
Each address has one of these forms:
```
label
label(offset)
label1-label2
'external-name'
```
**Acceptance criteria.**
1. WHEN `EXTAB  P('GN M TABLE');` is coded THEN one word SHALL be defined.
2. WHEN `TABLES P(TABLE1,TABLE2,TABLE3);` is coded THEN three words SHALL be defined.
3. WHEN `ARGS   P(WKAREA(10),ENDLOC-START,'GN BUFFER CHAINS');` is coded THEN three words SHALL be defined.
4. WHEN `TLTH   BP(TAB2-TAB1,TAB3-TAB2,TABEND-TAB3);` is coded THEN three bytes SHALL be defined.
**Open questions.**
- What is the value of each form? The manual names the forms only. In particular it does not say what `label(offset)` and `label1-label2` evaluate to, whether `offset` may be an expression or an equated symbol, or whether the labels of a difference must be in the same location.
- What does the assembler do with a BP element whose value does not fit in a byte?
- What does the assembler do with P or BP outside location 0? No error number is given (E118 concerns constants).

#### DIR-23: LOCATION concept and numbering (manual pp. 19-20)
**Rule.** Any relocatable or absolute label (not an equated symbol) must be assigned to a location. The compiler assigns each label an ordered pair: a location number and the label's relative address (byte offset) within that location. The pair is written to the relocatable object file with the compiler's internal representation of the label. When an absolute program is created, an absolute address is assigned to the location number. At the start of a compilation the location number is implicitly zero, the number always assigned to the main location. All the code that belongs to a program must be generated in the main location. Storage areas that must be initialised to zero appear in other locations, each introduced by a LOCATION statement. Location numbers are assigned in ascending sequence, 0 for the main location, 1 for the first named location.
**Acceptance criteria.**
1. WHEN compilation starts THEN the current location SHALL be 0.
2. WHEN the first `LOCATION(...)` statement is coded THEN its location number SHALL be 1, and the number of each later location SHALL be one greater than the previous.
3. WHEN a label is defined THEN the object file SHALL record its location number and relative address.
**Open questions.**
- What is the binary or decimal syntax of the relocatable object file? Not in these pages.

#### DIR-24: LOCATION statement forms (manual p. 20)
**Rule.** A LOCATION statement has four forms. "No label is permitted." WORK is the only location name that does not need apostrophes. A name in apostrophes may contain blanks, which are retained; the apostrophes are not part of the name. The location-name appears in the list of LOCATIONS in the decimal object program, which the linker uses to determine the storage to allocate for each area.
**Forms.**
```
LOCATION(WORK);
LOCATION(WORK,alignment);
LOCATION('location-name');
LOCATION('location-name',alignment);
```
**Acceptance criteria.**
1. WHEN `LOCATION(WORK);` is coded THEN a location named `WORK(module-name)` SHALL be created (DIR-26).
2. WHEN `LOCATION(WORK,256);` is coded THEN the location SHALL be described with alignment 256.
3. WHEN `LOCATION('IO KEYBOARD FLAGS');` is coded THEN a location named `IO KEYBOARD FLAGS` (blanks kept, apostrophes excluded) SHALL be created.
4. WHEN `LOCATION('IO KEYBOARD BUFFER',256);` is coded THEN the location SHALL be named `IO KEYBOARD BUFFER` with alignment 256.
**Open questions.**
- What does the assembler do with a label on a LOCATION statement? The manual says it is not permitted and names no error.
- May the alignment be an equated symbol or expression, and must it be a power of two? The manual describes it as "divisible by, say, 256".
- Do statements after a LOCATION statement belong to that location until the next LOCATION statement? The manual says a LOCATION statement "introduces" a location; it does not say how a location ends or how to return to the main location.

#### DIR-25: Duplicate locations (manual p. 70)
**Rule.** A location name may be used once per program.
**Acceptance criteria.**
1. WHEN a LOCATION name is used a second time THEN the assembler SHALL report E117 "Location xxx has already been used in this program. The statement has been ignored."
**Errors.** E117.
**Open questions.**
- Are location names compared with blanks and letter case significant? The E117 action text says only "Avoid duplicating the name of a standard location from the source library file".

#### DIR-26: The WORK location name (manual p. 20)
**Rule.** A module can have only one WORK location, because "the segment loader uses the module's title to create a special name for this particular location: WORK(module-name)". The apostrophes of the TITLE statement are not used in the name. Any blanks in the module name are included.
**Acceptance criteria.**
1. WHEN `TITLE('GN MESSAGE HANDLER');` and `LOCATION(WORK);` are coded THEN the location name SHALL be `WORK(GN MESSAGE HANDLER)`.
**Open questions.**
- Does the assembler write the composed name `WORK(module-name)` to the object file, or write `WORK` and leave the composition to the segment loader? The manual attributes it to the loader.
- What does the assembler do with a second `LOCATION(WORK)`? The manual says only that a module can have one.
- What is the WORK name when the module has no TITLE (is it `WORK(UNNAMED ROUTINE)`)?

#### DIR-27: Location alignment (manual p. 20)
**Rule.** The alignment value, if present, becomes part of the location's description. Location descriptions in the relocatable object file have one of two forms: `Location-name (number, size)` and `Location-name (number, size, alignment)`. The absolute address assigned to the beginning of a location is guaranteed to be a multiple of the alignment value. If no alignment value is present, it is assumed to be 1.
**Acceptance criteria.**
1. WHEN a location has no alignment value THEN its description SHALL be `Location-name (number, size)` and its alignment SHALL be taken as 1.
2. WHEN a location has an alignment value THEN its description SHALL be `Location-name (number, size, alignment)`.
**Open questions.**
- What is "size" (bytes allocated in the location)? The manual does not define it.
- What is the exact text format of these descriptions, and is the main location (0) described?

#### DIR-28: FILE statement (manual pp. 20, 22-23)
**Rule.** FILE includes a set of source statements declared as a file and stored on the compilation templates disk. FILE statements "are normally used only to define entire locations and their contents" and customarily appear at the end of the module, after all local locations (p. 20). The syntax box shows an empty label field. The external-file-name must match the name on a file header in the "file library" that begins on page 17 of the compilation templates. The name may contain blanks, "as long as the blanks match in the two copies of the names". `FILE('MT TIMER');` starts a search from page 17 for the header `/FILE MT TIMER.` (the final full stop is not part of the name). If found, all lines after the header, up to but not including `/FILE (END).`, are included in the source program. The last file in the library is followed by `/FILE (END OF LIBRARY).` in addition to its end-of-file marker. "Whatever is printed in the program's compilation listing is what the compiler sees and compiles." In the listing, included lines cannot be distinguished from the program's own text "except that they are preceded by a FILE statement". To show where the included text ends, follow the final FILE statement with a comment such as `*--- End of external files.`
**Forms.**
```
FILE('external-file-name');
```
**Acceptance criteria.**
1. WHEN `FILE('MT TIMER');` is coded and the library has `/FILE MT TIMER.` THEN the lines following the header up to `/FILE (END).` SHALL be compiled in place of the statement.
2. WHEN the source lines are
```
        FILE('MT TIMER');
* ---- End of external file.
```
and the library file is
```
/FILE MT TIMER.
        LOCATION('MT TIMER');
*
TIMER  B.5;     Overflow counters.
TIMERL B;       Basic counter.
/FILE (END).
```
THEN the compiled lines SHALL be
```
        LOCATION('MT TIMER');
*
TIMER  B.5;     Overflow counters.
TIMERL B;       Basic counter.
* ---- End of external file.
```
3. WHEN the file is not in the library THEN the assembler SHALL report E120 "File xxx is not in the library." (action: "Check for correct spelling. Make sure the source library exists and begins on the correct page.")
4. WHEN the blanks in the name differ from those in the header THEN the file SHALL NOT match.
**Errors.** E120.
**Open questions.**
- Does the FILE statement itself appear in the listing? Page 22 says included lines are "preceded by a FILE statement", but the example listing on p. 23 does not show the FILE line.
- Where does the new assembler find the library (page 17 of the compilation templates is a Stage2 detail), and what is its file format?
- May an included file contain FILE statements (nesting)?
- Is the file name compared case-sensitively?
- What does the assembler do with a label on a FILE statement?

#### DIR-29: Conditional compilation (manual pp. 21-22)
**Rule.** Sections of code may be declared conditional by bracketing them in a pair of lines that each begin with a period. The first line specifies the conditions under which the code is compiled, and the last line contains only a single period. The two lines "cannot have any comments; the usual convention allowing a comment after a semicolon does not apply here. Everything on the introductory line is treated as part of the condition specification." By convention conditional code specifiers are enclosed in square brackets. Conditions are combined with `*` ("and") and `+` ("or"). "If the expression evaluates to zero, the following lines are skipped until a line with a period in column 1 is encountered. If the expression evaluates to anything else but zero, only the introductory line itself is skipped. The terminating line, if it consists only of a single period, is skipped in any case." Default conditions are set by statements at the end of the compilation templates; for a non-standard compilation they are changed by editing the templates, "using a final "1" to turn on a condition and a "0" to turn it off".
**Forms.**
```
.[ARABIC]
----------
.
```
```
.[ARABIC]*[6000]
.[ARABIC]+[6000]
```
Default-condition statements in the templates:
```
=[8000] '1
=[ARABIC] '0
=[6000] '0
```
**Generated code.** None.
**Acceptance criteria.**
1. WHEN `[ARABIC]` is off and the lines are `.[ARABIC]`, code lines, `.` THEN the code lines SHALL be skipped.
2. WHEN `[ARABIC]` is on THEN the code lines SHALL be compiled and the introductory line and the lone `.` line SHALL be skipped.
3. WHEN `.[ARABIC]*[6000]` is coded THEN the code SHALL be compiled only if both conditions are on.
4. WHEN `.[ARABIC]+[6000]` is coded THEN the code SHALL be compiled if either condition is on.
5. WHEN the default conditions above apply THEN [8000] SHALL be on and [ARABIC] and [6000] SHALL be off.
6. WHEN the introductory line has text after the condition THEN the assembler SHALL treat that text as part of the condition specification, not as a comment.
**Open questions.**
- The manual's own example line `.[ARABIC]       This line introduces conditional Arabic code.` carries explanatory text, which contradicts "cannot have any comments". How does the assembler treat trailing text there?
- How does a new assembler set and change conditions, since the manual describes only editing the Stage2 templates?
- What does a line with a period in column 1 inside a skipped section do when it is an introductory line (`.[X]`) and not a lone period: does it end the skip and is it then evaluated?
- What is the condition syntax beyond `[name]`, `*` and `+` (precedence, parentheses, unbracketed names)? What value does an unknown condition name have?

#### DIR-30: END statement (manual pp. 23, 70)
**Rule.** END signals that the end of the source program has been reached. It terminates the compilation. "No label or comment is allowed on the same line with the END statement. The compiler does not recognize an END statement unless it is alone on the line." If no END is found, the compiler reports E115 and inserts a dummy END.
**Forms.**
```
END;
```
**Acceptance criteria.**
1. WHEN a line contains only the statement `END;` THEN the assembler SHALL stop compiling.
2. WHEN an `END;` line carries a label or a comment THEN the assembler SHALL NOT recognise it as END.
3. WHEN the source ends without END THEN the assembler SHALL report E115 "No END statement was found in the program. A dummy END statement has been inserted." (action: "Unwanted source lines may have been compiled at the end").
4. WHEN lines follow END THEN the assembler SHALL NOT compile them.
**Errors.** E115. With the ERRORS option, an error detected before END is echoed after its line (DIR-3).
**Open questions.**
- Is `END` without a semicolon recognised? The manual shows `END;`.
- May the line be indented, and by how much? The syntax box shows `END;` in the statement field and statements cannot begin in column 1.

#### DIR-31: Errors in the main location (manual p. 68)
**Rule.** "Any error occurring in the main location causes three PAUSE statements (three zero bytes) to be inserted in the object stream." Errors are listed at the end of the program listing.
**Acceptance criteria.**
1. WHEN an error is reported while the current location is the main location THEN the assembler SHALL insert three zero bytes (three PAUSE statements) in the object stream.
**Open questions.**
- Are the three bytes inserted once per error or once per line with errors?
- Do errors in statements that generate no code (TITLE, OPTION, ENTRY) insert the bytes? Do E114 (a "warning" on p. 18) and E115 (found after the last line)?
- What happens for errors in other locations? The manual states the rule for the main location only.

### Cross-chapter open questions summary

- (SRC-17) Behaviour for lines longer than column 75.
- (SRC-6, SRC-9) Stage2 parenthesis and semicolon defects: reproduce or reject?
- (DIR-15) Textual-substitution pitfalls: reproduce or diagnose? How the stated result 2 arises.
- (DIR-17) `B.0;` in the main location versus E119.
- (DIR-19) Word value of a two-character string such as `'XY'`.
- (DIR-9) How an interrupt handler is placed at slot*8.
- (DIR-29) Condition-name definition mechanism outside Stage2 templates; behaviour of an introductory line inside a skipped section.
- (DIR-28) Library source outside Stage2.
- (SRC-11) Diagnostics for labels on directives that forbid them.

### Notes on: executable statements, transfers, load/store, macros, stack (manual pp. 24-41)


Conventions used in this draft.
- Source: the transcription in `.kiro/specs/mol80-assembler/manual/`. "p. N" is the manual page (PDF page = manual page + 4).
- `°` is the NOT sign, `*` the asterisk. MOL statements contain no blanks inside a statement (`A:B`). Statements on a line are separated by blanks.
- In the instruction-set appendix (pp. 71-99) the bytes are given as `[ ... ]`. A `*` before an item (`*s`, `*nn`, `*0`) marks a 16-bit value; it is stored low-order byte first (the manual says so for direct addressing, p. 29; `m,n:de` is `[17 n m]`, p. 73). The p. 71 text does not explain the `*`; this reading comes from the byte counts. In the appendix a lower-case prototype (`b`, `bc`, `de`) stands for any register of its class: `b` is any of B to L, `bc` is BC, DE or HL, and the prototype is read as upper case when disassembled (p. 71). The appendix prints the bytes of one case only (see OQ-G1).
- "Object code" for a form is quoted from the appendix only where the appendix lists it. Where the appendix has no entry this is stated, and no bytes are invented.
- Errors: E1nn numbers come from the error appendix (pp. 68-70). The manual never says which error a given malformed transfer raises; where an error is only plausible this is stated under **Open questions** and not under **Errors**.

General open questions that apply to the whole draft:
- OQ-G1. The appendix prints the bytes of one register per prototype (p. 71 says the prototype stands for any register of the class). Which byte each other register gives is not in the manual (the 8080 opcode tables are not reproduced). Is the assembler to take those from the Intel 8080 opcode map?
- OQ-G2. The appendix omits many forms that the text defines (general indexed stores, `(HL):HL<r>`, the fast stores `r:offset(H*)<L>`, the archaic forms, `BC:(BC)`, `DE:(DE)`, plain `HL:(BC)<A>`, and the stand-alone indirect forms `(BC):A`, `(HL):r`, `r:(HL)`). Bytes for those are not specified in the manual's appendix; where this draft quotes bytes for them they are read off other appendix entries and marked as such.


### Executable statements

#### XFR-1: Forms of executable statements (manual p. 24)
**Rule.** MOL has basic instructions (one per 8080 hardware instruction) and macro instructions ("expand to several machine instructions or ... provide ... alternative ways to represent single machine instructions"). "Instruction" means an executable statement; "statement" means any MOL statement including compiler directives. Every executable statement must have one of the forms listed below. A conditional statement `lexp? stmt` is itself a statement (recursive); `stmt` is one statement or a series of statements enclosed in parentheses.
**Forms.**
```
Verb with one argument     CALL(label), PAUSE(n)
Verb alone                 PAUSE, WAIT, RTN
Jump instructions          /rr, /(STK), /label, /label0-labeln(A)
Swap instructions          x:y/y:x
Transfer instructions      x:y
Conditional statements     lexp? stmt
```
**Acceptance criteria.**
1. WHEN a statement is neither an executable statement of one of these forms nor a compiler directive THEN it is not a valid MOL statement (the manual says any executable statement "must have one of the following forms"); the diagnostic is an open question.
2. WHEN `lexp? stmt` has `stmt` itself of the form `lexp2? stmt2` THEN the assembler SHALL accept it (recursive definition).
**Errors.** None tied to this rule by the manual.
**Open questions.** (a) Is E109 "#10 is not a valid statement. The statement has been ignored." (p. 69) the diagnostic for a statement of no valid form? (b) Jumps, `CALL`, `PAUSE`, `WAIT`, `RTN` and conditional statements are defined in later chapters and are outside this draft.

#### XFR-2: Transfer statement operand classes (manual pp. 24-25)
**Rule.** In `x:y` the colon is read "to". `x` can be a register name, a memory reference, a literal operand, or an expression built from such elements. `y` can be only a register name or a memory reference. The first group (register transfers) has register names for both `x` and `y` (p. 25). Transfer statements are presented in seven groups: register transfer, load and store, word-oriented load and store macros, indexed load and store macros, stack operations, logical instructions, arithmetic instructions. In each group basic instructions are presented first, then macros.
**Forms.**
```
x:y
```
**Acceptance criteria.**
1. WHEN the destination `y` of a transfer is a literal (e.g. `A:5`) THEN the statement is not a valid transfer ("y can be only a register name or a memory reference").
2. WHEN the source `x` is a register, a memory reference, a literal, or an expression of these, and `y` is a register or memory reference THEN the statement is a transfer statement; whether it is one of the defined forms is decided by the sections that follow.
**Errors.** Not stated.
**Open questions.** Which error, if any, is raised for an invalid destination?

---

### Register transfer instructions

#### XFR-3: Single-register transfer r1:r2 (manual p. 26)
**Rule.** `r1:r2` transfers the contents of r1 to r2; r1 and r2 are each A, B, C, D, E, H, or L. No arithmetic or logical operation takes place and no flags are set. Each is a one-byte machine instruction (49 such instructions, p. 26).
**Forms.**
```
r1:r2
```
**Generated code.** One byte. The appendix lists `b:c` -> `B:C` -> `[ 72 ]`, `bc:b` -> `C:B` -> `[ 65 ]`, `bc:d` -> `C:D` -> `[ 81 ]`.
**Acceptance criteria.**
1. WHEN `B:C` is compiled THEN the assembler SHALL emit `72`.
2. WHEN `C:B` is compiled THEN the assembler SHALL emit `65`.
3. WHEN `C:D` is compiled THEN the assembler SHALL emit `81`.
4. WHEN a register transfer is executed THEN no condition flag SHALL be affected (p. 26, p. 64: "None of the flags are affected by ... register transfers").
**Errors.** None tied to this rule by the manual.
**Open questions.** (a) Is `r:r` (e.g. `B:B`) a legal one-byte instruction? The manual counts 49 instructions among 7 registers (7 x 7 = 49 includes `r:r`) but does not say so. (b) Is E111 "In the statement xxx, xxxxxx is not a valid register. Register A has been used." (p. 69) raised for an invalid register name here?

#### XFR-4: NOT(A):A and °A:A (manual p. 26)
**Rule.** `NOT(A):A` is included in the register-transfer group as the 50th instruction. It complements A bit by bit and, unlike all other logical instructions, affects no flags. `°A:A` is an alternative spelling (the degree sign is a NOT sign).
**Forms.**
```
NOT(A):A
°A:A
```
**Generated code.** Both -> `NOT(A):A` -> `[ 47 ]`, 1 byte (appendix p. 72).
**Acceptance criteria.**
1. WHEN `NOT(A):A` is compiled THEN the assembler SHALL emit `47`.
2. WHEN `°A:A` is compiled THEN the assembler SHALL emit `47`.
3. WHEN `NOT(A):A:L` is compiled THEN it SHALL equal `NOT(A):A A:L` (see XFR-9). No form `NOT(A):L<A>` is provided: the manual says the chained form makes such a macro unnecessary (p. 28).
4. WHEN `NOT(A):A` or `°A:A` is executed THEN no flag SHALL be affected (pp. 26, 63).
**Open questions.** Is `°` accepted with operands other than A in this group? The manual says "Later we will see other instances of this use of the degree sign" (`°FC:FC` is on p. 63).

#### XFR-5: Register-pair operands in transfers (manual p. 26)
**Rule.** Either or both operands of a register transfer may be a register pair (BC, DE, or HL); the macro expands to single-register transfers. "It is illegal to use pairs of letters other than BC, DE or HL." Transfers involving SP are in STACK OPERATIONS.
**Forms.**
```
r:rr
rr:r
rr1:rr2
```
r ranges over A, B, C, D, E, H, L; rr over BC, DE, HL.
**Generated code.** Expansions given by the manual:
```
DE:HL    is expanded to    D:H E:L
A:BC     is expanded to    A:C 0:B
C:BC     is expanded to    0:B
BC:A     is expanded to    C:A
BC:C     is expanded to    nothing
```
Appendix bytes (representative registers): `b:bc` -> `B:C 0:B` -> `[ 72 6 0 ]` (3 bytes); `c:bc` -> `0:B` -> `[ 6 0 ]` (2 bytes); `bc:b` -> `C:B` -> `[ 65 ]`; `bc:d` -> `C:D` -> `[ 81 ]`; `bc:de` -> `B:D C:E` -> `[ 80 89 ]` (2 bytes).
**Acceptance criteria.**
1. WHEN `DE:HL` is compiled with no work register THEN the assembler SHALL expand it to `D:H E:L`.
2. WHEN `A:BC` is compiled THEN the assembler SHALL expand it to `A:C 0:B`.
3. WHEN `C:BC` is compiled THEN the assembler SHALL expand it to `0:B` (`[ 6 0 ]`).
4. WHEN `BC:A` is compiled THEN the assembler SHALL expand it to `C:A`.
5. WHEN `BC:C` is compiled THEN the assembler SHALL generate no code.
6. WHEN `B:BC` is compiled THEN the assembler SHALL emit `72 6 0`.
7. WHEN `BC:DE` is compiled THEN the assembler SHALL emit `80 89`.
8. WHEN a pair of letters other than BC, DE or HL is used as a register pair (e.g. `AB:DE`) THEN the statement is illegal (p. 26).
**Errors.** The manual says only that such pairs are "illegal"; no error number is given.
**Open questions.** (a) Which error is raised for a pair other than BC, DE, HL (E111, E122 and E104/E106 are the nearest messages)? (b) What does `BC:BC` (same pair on both sides) compile to? The manual gives only `BC:C` -> nothing. (c) Do the expansions of `rr1:rr2` apply to every distinct pair combination? The manual shows `DE:HL` on p. 26 and the appendix prototype `bc:de` (`B:D C:E`) on p. 72.

#### XFR-6: Work-register list (manual pp. 26-27)
**Rule.** A register transfer may be followed by a work-register list: `r1:r2<work-register-list>`, where the list holds one or more general register names separated by commas. A work register is a register whose origin contents need not be preserved. "The angle brackets are read as 'using'". After a register has been used as a work register "its contents are undefined and no attempt should be made to predict what those contents will be." Only certain specific MOL instructions allow work registers; for each such instruction the choice of work registers is "strictly limited".
**Forms.**
```
r1:r2<work-register-list>
```
**Acceptance criteria.**
1. WHEN `x<y,z>` is written for a statement that accepts that work list THEN the assembler SHALL parse the comma-separated registers as the list.
2. WHEN a work-register list is attached to a statement that does not allow one, or names a register that statement does not allow THEN the form is not a defined MOL statement ("only certain specific MOL instructions allow" work registers and the choice is "strictly limited", p. 27); the diagnostic is an open question.
3. WHEN a statement has the form `x<y>:z` THEN it SHALL be treated as equivalent to `x:z` for chaining (p. 27; see XFR-9).
**Errors.** None tied to this rule by the manual.
**Open questions.** (a) Which error is raised for a work-register list the statement does not allow? (b) Is a work-register list checked for duplicate registers, or for naming the destination register? (The statements of this draft that take work registers are XFR-7, WM-3, WM-4, IX-5, IX-6; the arithmetic ones are in a later chapter.)

#### XFR-7: Swap of HL and DE, one machine instruction (manual pp. 26-27)
**Rule.** `DE:HL` and `HL:DE` are normally expanded to two machine instructions. If the first register pair of the transfer is named in the work-register list, the statement is compiled as the single one-byte machine instruction "swap HL and DE". The same instruction can be written four ways:
**Forms.**
```
DE:HL<DE>
HL:DE<HL>
DE:HL/HL:DE
HL:DE/DE:HL
```
**Generated code.** All four -> `DE:HL/HL:DE` -> `[ 235 ]`, 1 byte (appendix pp. 72-73). Without the work register `DE:HL` expands to `D:H E:L` (see XFR-5).
**Acceptance criteria.**
1. WHEN `DE:HL<DE>` is compiled THEN the assembler SHALL emit `235`.
2. WHEN `HL:DE<HL>` is compiled THEN the assembler SHALL emit `235`.
3. WHEN `DE:HL/HL:DE` is compiled THEN the assembler SHALL emit `235`.
4. WHEN `HL:DE/DE:HL` is compiled THEN the assembler SHALL emit `235`.
5. WHEN `DE:HL` is compiled without work register THEN the assembler SHALL expand it to `D:H E:L`.
**Open questions.** (a) What does `DE:HL<HL>` compile to (the work register is the second pair)? (b) What does `DE:HL<A>` compile to? (c) Does `DE:HL<DE,HL>` give the one-byte swap? The rule says "if the first of the two register pairs is named in a work-register list"; `<DE,HL>` names it, but the manual does not discuss lists of more than one register here.

#### XFR-8: Swaps between register pairs (manual p. 27)
**Rule.** Only the HL/DE swap is a machine instruction. MOL macros allow all the other swaps between register pairs, with the expansions below.
**Forms.**
```
Statements        Expansions
BC:DE/DE:BC       DE:HL/HL:DE BC:STK STK:HL/HL:STK STK:BC DE:HL/HL:DE.
BC:HL/HL:BC       BC:STK STK:HL/HL:STK STK:BC.
DE:BC/BC:DE       DE:HL/HL:DE BC:STK STK:HL/HL:STK STK:BC DE:HL/HL:DE.
DE:HL/HL:DE       DE:HL/HL:DE.
HL:BC/BC:HL       BC:STK STK:HL/HL:STK STK:BC.
HL:DE/DE:HL       DE:HL/HL:DE.
```
**Generated code.** (appendix p. 72)
```
BC:DE/DE:BC   5 bytes  [ 235 197 227 193 235 ]
BC:HL/HL:BC   3 bytes  [ 197 227 193 ]
DE:BC/BC:DE   5 bytes  [ 235 197 227 193 235 ]
DE:HL/HL:DE   1 byte   [ 235 ]
HL:BC/BC:HL   3 bytes  [ 197 227 193 ]
HL:DE/DE:HL   1 byte   [ 235 ]
```
**Acceptance criteria.**
1. WHEN `BC:DE/DE:BC` is compiled THEN the assembler SHALL emit `235 197 227 193 235`.
2. WHEN `DE:BC/BC:DE` is compiled THEN the assembler SHALL emit `235 197 227 193 235`.
3. WHEN `BC:HL/HL:BC` is compiled THEN the assembler SHALL emit `197 227 193`.
4. WHEN `HL:BC/BC:HL` is compiled THEN the assembler SHALL emit `197 227 193`.
5. WHEN `DE:HL/HL:DE` or `HL:DE/DE:HL` is compiled THEN the assembler SHALL emit `235`.
6. WHEN a pair swap is executed THEN no flag SHALL be affected (p. 64: "None of the flags are affected by ... register transfers and exchanges"; the expansions use only exchanges and stack operations other than `STK:A`).
**Open questions.** Is `x:y/y:x` with mismatched halves (e.g. `BC:DE/DE:HL`) an error? The manual defines only the six matched statements above.

#### XFR-9: Chained transfers (manual pp. 27-28)
**Rule.** Where two adjacent instructions have matching operands facing each other (the output of the first is the input of the second), one of the two identical operands may be omitted to chain them. The simple rule applies to transfer statements, arithmetic and logical statements, and simple stack operations alike. A work-register list `<y>` between the operands is ignored for matching: the two examples with `<DE>` embedded "are legal because of the general rule that any statement of the form x<y>:z is equivalent to x:z" (p. 27). The manual names two other kinds of chaining, comma chaining of stack operations (STK-8) and expression chaining of arithmetic and logical operations (later chapters).
**Forms.**
```
NOT(A):A A:L       can be reduced to     NOT(A):A:L
DE:HL<DE> HL:BC    can be reduced to     DE:HL<DE>:BC
DE:HL<DE> L:A      can be coded as       DE:HL<DE>:A
A:B B:C C:D        can be reduced to     A:B:C:D
0:A 0:B 0:C        can be changed to     0:A:B:C
A**B:A A:BC BC:STK    can be reduced to    A**B:A:BC:STK
DE+1:DE DE:HL<DE>     can be reduced to    DE+1:DE:HL<DE>
```
**Acceptance criteria.** Each pair must compile to the same bytes as its unchained form:
1. WHEN `NOT(A):A:L` is compiled THEN it SHALL equal `NOT(A):A A:L`.
2. WHEN `DE:HL<DE>:BC` is compiled THEN it SHALL equal `DE:HL<DE> HL:BC`.
3. WHEN `DE:HL<DE>:A` is compiled THEN it SHALL equal `DE:HL<DE> L:A`.
4. WHEN `A:B:C:D` is compiled THEN it SHALL equal `A:B B:C C:D`.
5. WHEN `0:A:B:C` is compiled THEN it SHALL equal `0:A A:B B:C` (the chaining rule read in reverse). The manual says `0:A 0:B 0:C` "can be changed to" `0:A:B:C` and that this "applies a little ingenuity to conserve both storage and execution time" (p. 28).
6. WHEN `A**B:A:BC:STK` is compiled THEN it SHALL equal `A**B:A A:BC BC:STK`.
7. WHEN `DE+1:DE:HL<DE>` is compiled THEN it SHALL equal `DE+1:DE DE:HL<DE>`.
8. WHEN `DE:HL<DE> HL+1:HL` is compiled THEN the assembler SHALL NOT chain them ("HL and HL+1 don't match").
9. WHEN `STK:DE,HL HL:STK` is presented THEN it SHALL NOT be chained further as written; the manual says it cannot be chained "without first dechaining its first statement", giving the equivalent form `STK:DE STK:HL:STK`.
**Open questions.** (a) Must the assembler turn adjacent unchained statements into chains (e.g. to turn `0:A 0:B 0:C` into the shorter `0:A:B:C`)? The manual describes chaining as notation the programmer writes ("can be reduced to"), apart from the compound-statement transformation in WM-6 and WM-7. (b) Is there a limit on chain length? The examples reach four operands. (c) What are the bytes of `0:A:B:C`? The manual gives no expansion; by the chaining rule it is `0:A A:B B:C`.

#### XFR-10: Condition flags and transfer statements (manual pp. 26, 29, 63-64)
**Rule.** Register transfers, loads, stores, exchanges and stack operations do not affect the condition flags. The exceptions the manual names: `STK:A` restores the flags (p. 64); `0:A` is an exclusive OR that sets FZ and FP and clears FC, FS and the auxiliary carry (p. 63); the expansions that contain `HL+BC:HL` or `HL+DE:HL` affect FC (p. 63; see IX-3). `NOT(A):A` affects no flags (p. 26).
**Acceptance criteria.**
1. WHEN a register transfer, a load or store other than `0:A`, a register-pair swap, or a push or pop other than `STK:A` is executed THEN no condition flag SHALL be affected.
2. WHEN `STK:A` is executed THEN the flags SHALL be restored from the stack.
**Open questions.** None. (The assembler only generates code; the manual describes these effects for the programmer.)

---

### Load and store instructions

#### LS-1: Direct addressing load and store (manual p. 29)
**Rule.** Direct load/store instructions transfer data between a register and the main-storage location `ss`. They do not affect condition flags. Each contains a 16-bit address `ss`, "with the low-order 8 bits preceding the high-order 8 bits".
**Forms.**
```
ss:A     transfer the contents of location ss to A
ss:HL    transfer the contents of location ss to L and
          location ss+1 to H
A:ss     transfer A to location ss
HL:ss    transfer L and H to locations ss and ss+1
```
`ss` is a 16-bit address; the appendix writes it `s`, "a label in the program" (p. 71). Subscripted labels also appear as direct operands (`STRING(8):A`, `LIST(2)`, p. 34). The load/store group has no effect on the condition flags (p. 29).
**Generated code.** (appendix pp. 74-76)
```
s:A      3 bytes  [ 58 *s ]
s:HL     3 bytes  [ 42 *s ]
A:s      3 bytes  [ 50 *s ]
HL:s     3 bytes  [ 34 *s ]
```
**Acceptance criteria.**
1. WHEN `s:A` is compiled for a label s whose address is 4660 (hex 1234) THEN the assembler SHALL emit `58 52 18`.
2. WHEN `A:s` is compiled THEN the assembler SHALL emit `50` followed by the two address bytes, low then high.
3. WHEN `s:HL` is compiled THEN the assembler SHALL emit `42` then the address (low, high); the assembler SHALL treat the byte at s as L and the byte at s+1 as H.
4. WHEN `HL:s` is compiled THEN the assembler SHALL emit `34` then the address (low, high).
**Open questions.** (a) How is a relocatable `s` represented in the object (the appendix writes `*s` and `*rel`; the relocation scheme is not in these pages)? (b) Direct load or store of registers other than A and HL has no basic instruction; see WM-1 and WM-2.

#### LS-2: Indirect addressing load and store (manual p. 29)
**Rule.** Indirect forms treat the register pair as a 16-bit address, "with the high-order 8 bits in B, D, or H and the low-order 8 bits in C, E, or L". Like all load and store instructions they have no effect on the condition flags (p. 29).
**Forms.**
```
(BC):A  transfer the contents of location BC to A
(DE):A  transfer the contents of location DE to A
(HL):r  transfer the contents of location HL to register r
         (r is A, B, C, D, E, H, or L)
A:(BC)  transfer A to location BC
A:(DE)  transfer A to location DE
r:(HL)  transfer register r to location HL
         (r is A, B, C, D, E, H, or L)
```
**Generated code.** The appendix has no stand-alone entry for these forms. The bytes below are read off the macro entries that use them (pp. 75-80): `(BC):A` = `10`, `A:(BC)` = `2`, `(DE):A` = `26`, `A:(DE)` = `18`, `(HL):B` = `70`.
**Acceptance criteria.**
1. WHEN `(BC):A` is compiled THEN the assembler SHALL emit `10` (from appendix p. 75: `(BC):DE<A>` begins `10 95`).
2. WHEN `(DE):A` is compiled THEN the assembler SHALL emit `26` (appendix `(DE):BC<A>` begins `26 79`).
3. WHEN `A:(BC)` is compiled THEN the assembler SHALL emit `2` (appendix `DE:(BC)<A>` = `123 2 ...`).
4. WHEN `A:(DE)` is compiled THEN the assembler SHALL emit `18` (appendix `BC:(DE)<A>` = `121 18 ...`).
5. WHEN `(HL):C` is compiled THEN the assembler SHALL emit `78`, `(HL):B` -> `70`, `(HL):E` -> `94`, `(HL):D` -> `86`, `(HL):A` -> `126`, `(HL):L` -> `110`, `(HL):H` -> `102` (read off appendix pp. 76, 79, 80).
6. WHEN `C:(HL)` is compiled THEN the assembler SHALL emit `113`, `B:(HL)` -> `112`, `E:(HL)` -> `115`, `D:(HL)` -> `114`, `L:(HL)` -> `117`, `A:(HL)` -> `119` (read off appendix pp. 77-78; `H:(HL)` occurs in no appendix entry).
7. WHEN `(BC)` or `(DE)` is used as an operand with a register other than A THEN it is not one of the forms defined on p. 29 (the manual lists only `(BC):A`, `(DE):A`, `A:(BC)`, `A:(DE)`); the diagnostic is an open question.
**Open questions.** (a) Which error is raised for `(BC)` or `(DE)` with a register other than A? (b) Is `(HL):(HL)` valid? It is not in the list on p. 29.

#### LS-3: Immediate addressing (manual p. 29)
**Rule.** Immediate instructions load a literal into a register or store one byte at (HL). The manual says the load and store group has no effect on the condition flags (p. 29), with one exception that the manual itself shows: `0:A` is an exclusive-OR instruction (`[ 175 ]`) and "sets FZ and FP while clearing the other three flags" (p. 63). In the appendix `n` is 8 bits and `nn` 16 bits (p. 71).
**Forms.**
```
n:r     Enter n into register r (r is A, B, C, D, E, H, or L)
nn:rr   Enter the two bytes nn into the register pair rr
         (rr is BC, DE, or HL)
n:(HL)  Store n at the address specified by HL
```
n ranges over an 8-bit literal, nn over a 16-bit literal.
**Generated code.** (appendix pp. 73, 78)
```
0:A         1 byte   [ 175 ]
n:A         2 bytes  [ 62 n ]
n:b         2 bytes  [ 6 n ]       (b shown for B)
nn:de       3 bytes  [ 17 *nn ]    (shown for DE)
m,n:de      3 bytes  [ 17 n m ]
n:(HL)      2 bytes  [ 54 n ]
```
**Acceptance criteria.**
1. WHEN `0:A` is compiled THEN the assembler SHALL emit the single byte `175` (not `62 0`).
2. WHEN `5:A` is compiled THEN the assembler SHALL emit `62 5`.
3. WHEN `5:B` is compiled THEN the assembler SHALL emit `6 5`.
4. WHEN `300:DE` is compiled THEN the assembler SHALL emit `17 44 1`.
5. WHEN `7:(HL)` is compiled THEN the assembler SHALL emit `54 7`.
6. WHEN `0:B` is compiled THEN the assembler SHALL emit `6 0` (appendix `c:bc` -> `0:B` -> `[ 6 0 ]`).
7. WHEN `0:A` is executed THEN FZ and FP SHALL be set and FC, FS and the auxiliary carry cleared (p. 63).
**Errors.** None tied to this rule by the manual.
**Open questions.** (a) What happens when a value does not fit in 8 or 16 bits? (b) For negative literals see LS-9. (c) Is `0:r` for r other than A compiled specially? Only `0:A` has its own entry (`175`).

#### LS-4: Two-byte immediate operand written n,n (manual p. 30)
**Rule.** A two-byte immediate (nn) can be written as a single 16-bit value or as two unsigned 8-bit values `n,n:rr`. In `1,20:BC` B is set to 1 and C to 20, so the first value goes to the high register of the pair and the second to the low register (p. 30).
**Forms.**
```
n,n:rr
```
**Generated code.** Appendix: `m,n:de` -> `[ 17 n m ]` (3 bytes).
**Acceptance criteria.**
1. WHEN `1,20:BC` is compiled THEN B SHALL be set to 1, C to 20, BC to 276; the bytes SHALL be `1 20 1` (opcode `1` is the BC form in the appendix `P(rel):bc` entry).
2. WHEN `m,n:DE` is compiled THEN the assembler SHALL emit `17 n m`.
**Open questions.** The appendix lists `m,n:de` only. What are the opcodes for `n,n:BC` and `n,n:HL`? (`1` and `33` appear in other 3-byte entries, `P(rel):bc` and `-P(s):HL`, pp. 73-74.)

#### LS-5: Character strings as immediate operands (manual p. 30)
**Rule.** Any character string is split into single characters separated by commas and each converted to a decimal number. A pair of characters can be used as a two-byte immediate operand.
**Forms.**
```
'AB':DE is equivalent to 'A','B':DE
'AB' in any context becomes 65,66
'ABC' becomes               65,66,67
'WXYZ' becomes              86,87,88,89
```
**Generated code.** (appendix p. 73)
```
'x':A         [ 62 120 ]
'x':b         [ 6 120 ]
'xy':de       [ 17 121 120 ]
'x','y':de    [ 17 121 120 ]
'x':(HL)      [ 54 120 ]     (p. 78)
```
**Acceptance criteria.**
1. WHEN `'AB'` appears in any context THEN the assembler SHALL treat it as `65,66`.
2. WHEN `'ABC'` appears THEN it SHALL be `65,66,67`; `'WXYZ'` SHALL be `86,87,88,89`.
3. WHEN `'xy':DE` is compiled THEN the assembler SHALL emit `17 121 120` (x = 120, y = 121 in the appendix); `'AB':DE` therefore gives `17 66 65`.
4. WHEN `'x','y':DE` is compiled THEN the assembler SHALL emit `17 121 120`.
5. WHEN `'x':A` is compiled THEN the assembler SHALL emit `62 120`.
6. WHEN `'x':B` is compiled THEN the assembler SHALL emit `6 120`.
7. WHEN `'x':(HL)` is compiled THEN the assembler SHALL emit `54 120`.
**Open questions.** What happens when the number of characters does not match the destination (for example `'ABC':DE` or `'AB':A`)? The manual only says a pair of characters can be a two-byte operand. (Characters in subscripts: LS-11.)

#### LS-6: Pointer notation as immediate operand (manual p. 30)
**Rule.** An immediate operand may specify an 8-bit or 16-bit storage address using pointer notation `P(label):r`, `-P(label):r`, or `P(label1-label2):r`. The r may be A, B, C, D, E, H, L, (HL), BC, DE, or HL. "The amount of storage (a byte or a word) that is allocated ... is determined by the size of the register."
**Forms.**
```
P(label):r
-P(label):r
P(label1-label2):r
```
**Generated code.** (appendix pp. 73-74, 78-79; `P(s):SP` p. 80)
```
-P(s):bc                 3 bytes  [ 1 *-s ]
-P(s):HL                 3 bytes  [ 33 *-s ]
-P(abs):de               3 bytes  [ 17 *-abs ]
P(rel):bc                3 bytes  [ 1 *rel ]
P(rel(abs)):de           3 bytes  [ 17 *(rel+abs) ]
P(abs1-abs2):de          3 bytes  [ 17 *(abs1-abs2) ]
P(abs1-abs2):A           2 bytes  [ 62 (abs1-abs2) ]
P(s):(HL)                2 bytes  [ 54 s ]
P(rel1-rel2):(HL)        2 bytes  [ 54 (rel1-rel2) ]
P(s(offset)):(HL)        2 bytes  [ 54 (s+offset) ]
```
**Acceptance criteria.**
1. WHEN `P(label):BC` is compiled for a relocatable label THEN the assembler SHALL emit `1` followed by the 16-bit relocatable address (low, high).
2. WHEN `P(label):A` or any 8-bit register is compiled THEN one byte SHALL be allocated for the operand.
3. WHEN `P(label):HL` / `DE` / `BC` is compiled THEN two bytes SHALL be allocated.
4. WHEN `P(label):(HL)` is compiled THEN the assembler SHALL emit `54` then one byte.
5. WHEN `-P(s):BC` is compiled THEN the assembler SHALL emit `1` followed by the negated 16-bit address; `-P(s):HL` SHALL emit `33` then the negated address.
6. WHEN the destination is `SP` (`P(label):SP`, `P(label(offset)):SP`) THEN the form is valid (p. 38 and appendix p. 80), although the list of `r` on p. 30 does not include SP.
**Errors.** E108 "xxx has not been defined as a label." (p. 69) is the manual's message for an undefined label.
**Open questions.** (a) What happens when a label address does not fit in an 8-bit destination (`P(label):A`)? The manual says only that the size follows the register. (b) The text allows `-P(label):r` for every `r` listed on p. 30; the appendix lists only `-P(s):bc`, `-P(s):HL`, `-P(abs):de`. Are the other registers valid, given "The r in each of these forms may be ..."?

#### LS-7: Difference of two labels, P(label1-label2) (manual p. 30)
**Rule.** `P(label1-label2)` specifies an 8-bit or 16-bit absolute or relocatable value as the difference between two addresses. Restrictions: (1) the result cannot be both negative and relocatable, as in P(abs-rel); (2) if both labels are relocatable (P(rel1-rel2)) they "should lie within the same storage area (the same LOCATION statement)". Subscripts are not allowed in the difference expression (p. 31).
**Forms.**
```
P(label1-label2):r
```
**Acceptance criteria.**
1. WHEN `P(MSGEND-MSG):A;` is compiled with `MSG B('Error - pedagogic syntax'); MSGEND ;` THEN the assembler SHALL load A with the string length (MSGEND minus MSG).
2. WHEN `P(abs1-abs2):A` is compiled THEN the assembler SHALL emit `62` then the one-byte difference (appendix p. 74).
3. WHEN `P(abs1-abs2):DE` is compiled THEN the assembler SHALL emit `17` then the 16-bit difference.
4. WHEN the result of `P(label1-label2)` would be both negative and relocatable, as in `P(abs-rel)`, THEN the form is not allowed (p. 30, restriction 1).
5. WHEN a subscript appears inside the difference (`P(label1(n)-label2)`) THEN the form is not allowed (p. 31).
6. WHEN `P(rel1-rel2):(HL)` is compiled THEN the assembler SHALL emit `54` then the difference byte.
**Errors.** None tied to these rules by the manual.
**Open questions.** (a) Which error is raised for a negative relocatable result? (b) Which error is raised for a subscript in a difference? (c) Is two relocatable labels from different LOCATION statements an error? The manual says only that they "should lie within the same storage area".

#### LS-8: Two 8-bit addresses into a register pair, P(label1,label2) (manual p. 31)
**Rule.** `P(label1,label2):rr` enters two 8-bit addresses into a register pair with one machine instruction. The address of label1 goes to the high register and that of label2 to the low register. "The addresses of X and Y should each be less than 256."
**Forms.**
```
P(label1,label2):rr       (rr is BC, DE, or HL)
```
**Generated code.** Appendix: `P(abs1,abs2):de` -> `abs1,abs2:DE` -> `[ 17 abs2 abs1 ]` (3 bytes).
**Acceptance criteria.**
1. WHEN `P(X,Y):BC` is compiled THEN B SHALL receive the address of X and C the address of Y.
2. WHEN `P(abs1,abs2):DE` is compiled THEN the assembler SHALL emit `17`, abs2, abs1.
**Open questions.** What happens when an address is 256 or more? The manual says "should each be less than 256" and names no error.

#### LS-9: Negated immediate operands (instruction-set appendix pp. 73, 78)
**Rule.** The appendix lists negated immediates `-n`, `-nn` (text p. 30 mentions only `-P(label):r`).
**Generated code.** (appendix p. 73; `-n:(HL)` p. 78)
```
-n:A         [ 62 -n ]
-n:b         [ 6 -n ]
-nn:de       [ 17 *-nn ]
-n:(HL)      [ 54 -n ]
```
**Acceptance criteria.**
1. WHEN `-n:A` is compiled THEN the assembler SHALL emit `62` then the two's complement byte of n.
2. WHEN `-nn:DE` is compiled THEN the assembler SHALL emit `17` then the two's complement 16-bit value (low, high).
**Open questions.** The text chapter never describes `-n`. Is the encoding two's complement? The appendix prints the byte as `-n`, and the overview (p. 6) says arithmetic bytes are two's complement.

#### LS-10: Subscripts in pointer notation (manual p. 31)
**Rule.** A label can have a constant subscript to specify an address in an array of bytes or words. The subscript is always a byte offset, so `label(0)` is the same as `label`. Subscripts are not allowed in `label1-label2`. A subscript may be numeric, negative, an equated name in quotes, an expression containing an equated value in quotes, or a DUMMY-defined displacement.
**Forms.**
```
STRING(7)              numeric subscript
STRING(-3)             negative subscript
BUFFER("BUFLTH")       equated subscript
WKAREA("(PAR+3)")      expression containing an equated value
WKAREA("(TWO-5)")      expression with a negative result
TABLE(OFFSET)          displacement defined as a DUMMY address
```
**Generated code.** Appendix: `P(rel(abs)):de` -> `[ 17 *(rel+abs) ]`; `P(s(offset)):SP` -> `[ 49 *(s+offset) ]`; `P(s(offset)):(HL)` -> `[ 54 (s+offset) ]`.
**Acceptance criteria.**
1. WHEN `P(STRING(7)):DE` is compiled THEN the assembler SHALL emit `17` followed by (address of STRING + 7), low then high.
2. WHEN `P(STRING(0)):DE` is compiled THEN it SHALL equal `P(STRING):DE`.
3. WHEN `P(STRING(-3)):DE` is compiled THEN the operand SHALL be address of STRING minus 3.
4. WHEN `P(BUFFER("BUFLTH")):DE` is compiled THEN the assembler SHALL substitute the equated value BUFLTH as the subscript.
5. WHEN `P(TABLE(OFFSET)):DE` is compiled with OFFSET a DUMMY address THEN OFFSET SHALL act as the byte displacement.
**Errors.** E102 "The substitution string "xxx" is null. The literal 1 has been substituted." (p. 68) is the manual's message for a quoted name that has no value; its action says "supply an equate statement".
**Open questions.** None.

#### LS-11: Expressions in immediate operands (manual p. 31)
**Rule.** An immediate operand can contain an integer expression or consist entirely of one. The syntax rules are the ones given for integer-expr in an equate statement (defined in another chapter), with one restriction: an ASCII character cannot be used as a subscript unless it is enclosed in quotation marks. `label("LetterA")` with an equated symbol is also valid. If the character is a special character such as `:` the equate method is preferred.
**Forms.**
```
label('A') is incorrect.
label("'A'") is valid.
label("LetterA") is valid.
```
**Acceptance criteria.**
1. WHEN `label('A')` is used as a subscript THEN the assembler SHALL reject it.
2. WHEN `label("'A'")` is used THEN the assembler SHALL accept it and use 65 as the subscript.
3. WHEN `label("LetterA")` is used with LetterA equated to 65 THEN the assembler SHALL accept it and use 65.
**Errors.** None tied to this rule by the manual.
**Open questions.** (a) Which error is raised for `label('A')`? (b) The grammar of integer-expr is in the equate-statement section (earlier chapter), not on these pages.

---

### Word-oriented load and store macros

#### WM-1: Byte loads and stores by chaining; no byte macros (manual p. 32)
**Rule.** No macros are provided for loading and storing bytes. More power is obtained by chaining through A.
**Forms.**
```
s:A:r         (r is A, B, C, D, E, H, L, or (HL))
(BC):A:r      (r is A, B, C, D, E, H, L, or (HL))
(DE):A:r      (r is A, B, C, D, E, H, L, or (HL))
r:A:s         (r is A, B, C, D, E, H, L, or (HL))
r:A:(BC)      (r is A, B, C, D, E, H, L, or (HL))
r:A:(DE)      (r is A, B, C, D, E, H, L, or (HL))
```
s is a label (direct address).
**Acceptance criteria.**
1. WHEN `s:A:B` is compiled THEN it SHALL equal `s:A A:B` (`58 *s` then `A:B`).
2. WHEN `(BC):A:C` is compiled THEN it SHALL equal `(BC):A A:C`.
3. WHEN `B:A:s` is compiled THEN it SHALL equal `B:A A:s`.
4. WHEN `r:A:(DE)` is compiled THEN it SHALL equal `r:A A:(DE)`.
5. WHEN `r` is `(HL)` (`s:A:(HL)`, `(HL):A:s`) THEN it SHALL equal the two basic instructions chained (`s:A A:(HL)`, `(HL):A A:s`).
**Open questions.** What do `s:A:A` and `A:A:s` mean? `r` is listed as including `A`, and the chain then contains `A:A`, which the manual does not discuss.

#### WM-2: Direct word load/store through BC and DE (manual p. 32)
**Rule.** Loading or storing a word using a register other than HL is provided by four macros. (The manual's heading says "byte" for the register pair forms; "Load a byte into a register pair other than HL" is read here as word.)
**Forms.**
```
s:BC
s:DE
BC:s
DE:s
```
s is a label (direct address).
**Generated code.**
```
Examples          Expansions
WORD:BC           HL:STK WORD:HL:BC STK:HL.
WORD:DE           DE:HL/HL:DE WORD:HL DE:HL/HL:DE.
BC:WORD           HL:STK BC:HL:WORD STK:HL.
DE:WORD           DE:HL/HL:DE HL:WORD DE:HL/HL:DE.
```
Appendix (pp. 75-76):
```
s:BC     7 bytes  [ 229 42 *s 68 77 225 ]    HL:STK [s]:HL H:B L:C STK:HL
s:DE     5 bytes  [ 235 42 *s 235 ]           DE:HL/HL:DE [s]:HL DE:HL/HL:DE
s:HL     3 bytes  [ 42 *s ]
BC:s     7 bytes  [ 229 96 105 34 *s 225 ]    HL:STK B:H C:L HL:[s] STK:HL
DE:s     5 bytes  [ 235 34 *s 235 ]           DE:HL/HL:DE HL:[s] DE:HL/HL:DE
HL:s     3 bytes  [ 34 *s ]
```
**Acceptance criteria.**
1. WHEN `WORD:BC` is compiled THEN the assembler SHALL emit `229 42 lo hi 68 77 225`.
2. WHEN `WORD:DE` is compiled THEN the assembler SHALL emit `235 42 lo hi 235`.
3. WHEN `BC:WORD` is compiled THEN the assembler SHALL emit `229 96 105 34 lo hi 225`.
4. WHEN `DE:WORD` is compiled THEN the assembler SHALL emit `235 34 lo hi 235`.
**Open questions.** (a) Do these macros guarantee that HL (for the BC forms) and DE (for the DE forms) keep their values? The expansions save and restore them but the text does not say so. (b) The `WORD:BC` expansion `WORD:HL:BC` is the chain `WORD:HL HL:BC`; the appendix writes the second part as `H:B L:C` (bytes `68 77`).

#### WM-3: Word load through an index register (manual pp. 32-33)
**Rule.** Macros extend the byte-indirect instructions to words. The expansions for `(HL)` and `(DE)` take the low byte from the addressed location and the high byte from the next; the manual does not state this rule for the indirect macros, and the p. 33 text for `(BC):DE` differs (open question a). A work-register list names the registers destroyed. "Whenever one of these double-precision load or store macros uses a register pair as a work register, it is always the same as the index register pair" (p. 33).
**Forms.**
```
(HL):HL<r>       (r is A, B, C, D, or E)
(HL):rr<HL>      (rr is BC or DE)
(HL):rr          (rr is BC or DE)
(DE):rr<A,DE>    (rr is BC or HL)
(DE):rr<A>       (rr is BC or HL)
(BC):rr<A,BC>    (rr is DE or HL)
(BC):rr<A>       (rr is DE or HL)
```
**Generated code.**
```
Examples          Expansions
(HL):HL<B>        (HL):B HL+1:HL (HL):H B:L.
(HL):BC<HL>       (HL):C HL+1:HL (HL):B.
(DE):HL<A,DE>     (DE):A A:L DE+1:DE (DE):A A:H.
(DE):HL<A>        (DE):A A:L DE+1:DE (DE):A A:H DE-1:DE.
(BC):DE<A,BC>     (BC):A A:D BC+1:BC (BC):A A:E.
(BC):DE<A>        (BC):A A:D BC+1:BC (BC):A A:E BC-1:BC.
```
Appendix pp. 75-76:
```
(BC):DE<A>        6 bytes [ 10 95 3 10 87 11 ]   (BC):A A:E BC+1:BC (BC):A A:D BC-1:BC
(BC):DE<A,BC>     5 bytes [ 10 95 3 10 87 ]
(BC):HL<A>        6 bytes [ 10 111 3 10 103 11 ]
(BC):HL<A,BC>     5 bytes [ 10 111 3 10 103 ]
(DE):BC<A>        6 bytes [ 26 79 19 26 71 27 ]
(DE):BC<A,DE>     5 bytes [ 26 79 19 26 71 ]
(DE):HL<A>        6 bytes [ 26 111 19 26 103 27 ]
(DE):HL<A,DE>     5 bytes [ 26 111 19 26 103 ]
(HL):BC           4 bytes [ 78 35 70 43 ]        (HL):C HL+1:HL (HL):B HL-1:HL
(HL):BC<HL>       3 bytes [ 78 35 70 ]
(HL):DE           4 bytes [ 94 35 86 43 ]
(HL):DE<HL>       3 bytes [ 94 35 86 ]
```
**Acceptance criteria.**
1. WHEN `(HL):BC<HL>` is compiled THEN the assembler SHALL emit `78 35 70`.
2. WHEN `(HL):BC` is compiled THEN the assembler SHALL emit `78 35 70 43` (HL restored).
3. WHEN `(HL):DE<HL>` is compiled THEN the assembler SHALL emit `94 35 86`.
4. WHEN `(HL):DE` is compiled THEN the assembler SHALL emit `94 35 86 43`.
5. WHEN `(DE):HL<A,DE>` is compiled THEN the assembler SHALL emit `26 111 19 26 103` (appendix; expansion `(DE):A A:L DE+1:DE (DE):A A:H`).
6. WHEN `(DE):HL<A>` is compiled THEN the assembler SHALL emit `26 111 19 26 103 27`.
7. WHEN `(DE):BC<A>` is compiled THEN the assembler SHALL emit `26 79 19 26 71 27`; `(DE):BC<A,DE>` -> `26 79 19 26 71`.
8. WHEN `(BC):HL<A>` is compiled THEN the assembler SHALL emit `10 111 3 10 103 11`; `(BC):HL<A,BC>` -> `10 111 3 10 103`.
9. WHEN `(BC):DE<A>` is compiled THEN the assembler SHALL emit `10 95 3 10 87 11`; `(BC):DE<A,BC>` -> `10 95 3 10 87`.
10. WHEN `(HL):HL<B>` is compiled THEN the assembler SHALL expand it to `(HL):B HL+1:HL (HL):H B:L`.
11. WHEN `(HL):HL` (without a work register) is written THEN it is not a defined form: p. 33 says all the indirect macros "except (HL):HL" come in two forms, and only `(HL):HL<r>` is listed.
**Open questions.** (a) The text on p. 33 expands `(BC):DE<A,BC>` to `(BC):A A:D BC+1:BC (BC):A A:E` and `(BC):DE<A>` likewise with `BC-1:BC`, so D comes from the first byte. The appendix p. 75 expands `(BC):DE<A>` to `(BC):A A:E BC+1:BC (BC):A A:D BC-1:BC` (bytes `10 95 3 10 87 11`), so E comes from the first byte. The text examples for `(HL)` and `(DE)` agree with the appendix (low register first). Which is authoritative for `(BC):DE`? Acceptance criterion 9 uses the appendix bytes; the p. 33 text would give `10 87 3 10 95` for `<A,BC>`. (b) The appendix has no entry for `(HL):HL<r>`, so its bytes are not specified. (c) What does `(HL):HL<r>` do for r = H or L? The manual lists r as A, B, C, D or E. (d) Is `(HL):HL<r>` followed by `HL+1:HL` a compound statement? WM-6 excludes `(HL):HL`.

#### WM-4: Word store through an index register (manual pp. 33-34)
**Rule.** Store word indirect, low byte at the addressed location and high byte at the next.
**Forms.**
```
HL:(HL)<A,HL>
HL:(HL)<A>
rr:(HL)<HL>      (rr is BC or DE)
rr:(HL)          (rr is BC or DE)
rr:(DE)<A,DE>    (rr is BC, DE, or HL)
rr:(DE)<A>       (rr is BC, DE, or HL)
rr:(BC)<A,BC>    (rr is BC, DE, or HL)
rr:(BC)<A>       (rr is BC, DE, or HL)
```
**Generated code.**
```
Examples          Expansions
DE:(HL)<HL>       E:(HL) HL+1:HL D:(HL).
DE:(HL)           E:(HL) HL+1:HL D:(HL) HL-1:HL.
BC:(BC)<A,BC>     C:A A:(BC) B:A BC+1:BC A:(BC).
BC:(BC)<A>        C:A A:(BC) B:A BC+1:BC A:(BC) BC-1:BC.
HL:(HL)<A,HL>     H:A L:(HL) HL+1:HL A:(HL).
HL:(HL)<A>        H:A L:(HL) HL+1:HL A:(HL) HL-1:HL.
```
Appendix pp. 77-78:
```
BC:(HL)           4 bytes [ 113 35 112 43 ]
BC:(HL)<HL>       3 bytes [ 113 35 112 ]
DE:(HL)           4 bytes [ 115 35 114 43 ]
DE:(HL)<HL>       3 bytes [ 115 35 114 ]
HL:(HL)<A>        5 bytes [ 124 117 35 119 43 ]
HL:(HL)<A,HL>     4 bytes [ 124 117 35 119 ]
DE:(BC)<A>        6 bytes [ 123 2 122 3 2 11 ]
DE:(BC)<A,BC>     5 bytes [ 123 2 122 3 2 ]
HL:(BC)<A,BC>     5 bytes [ 125 2 124 3 2 ]
BC:(DE)<A>        6 bytes [ 121 18 120 19 18 27 ]
BC:(DE)<A,DE>     5 bytes [ 121 18 120 19 18 ]
HL:(DE)<A>        6 bytes [ 125 18 124 19 18 27 ]
HL:(DE)<A,DE>     5 bytes [ 125 18 124 19 18 ]
```
**Acceptance criteria.**
1. WHEN `DE:(HL)<HL>` is compiled THEN the assembler SHALL emit `115 35 114`.
2. WHEN `DE:(HL)` is compiled THEN the assembler SHALL emit `115 35 114 43`.
3. WHEN `BC:(HL)<HL>` is compiled THEN the assembler SHALL emit `113 35 112`; `BC:(HL)` -> `113 35 112 43`.
4. WHEN `HL:(HL)<A,HL>` is compiled THEN the assembler SHALL emit `124 117 35 119`; `HL:(HL)<A>` -> `124 117 35 119 43`.
5. WHEN `BC:(BC)<A,BC>` is compiled THEN the assembler SHALL expand it to `C:A A:(BC) B:A BC+1:BC A:(BC)`; with `<A>` it SHALL add `BC-1:BC`.
6. WHEN `DE:(BC)<A,BC>` is compiled THEN the assembler SHALL emit `123 2 122 3 2`; `DE:(BC)<A>` -> `123 2 122 3 2 11`.
7. WHEN `HL:(BC)<A,BC>` is compiled THEN the assembler SHALL emit `125 2 124 3 2`.
8. WHEN `BC:(DE)<A,DE>` is compiled THEN the assembler SHALL emit `121 18 120 19 18`; `BC:(DE)<A>` -> `121 18 120 19 18 27`.
9. WHEN `HL:(DE)<A,DE>` is compiled THEN the assembler SHALL emit `125 18 124 19 18`; `HL:(DE)<A>` -> `125 18 124 19 18 27`.
10. WHEN `HL:(HL)` (without `<A>`) is written THEN it is not a defined form (only `HL:(HL)<A,HL>` and `HL:(HL)<A>` are listed).
**Open questions.** (a) The text lists `rr:(DE)` and `rr:(BC)` for rr = BC, DE or HL, so `DE:(DE)<...>` and `BC:(BC)<...>` are included; the appendix has no entry for them, and the text shows an expansion only for `BC:(BC)`. What are the bytes of `BC:(BC)<A>`, `BC:(BC)<A,BC>`, `DE:(DE)<A>` and `DE:(DE)<A,DE>`? (b) The appendix has `HL:(BC)<A,BC>` but no plain `HL:(BC)<A>`, although all other pairs have both forms (appendix p. 77). Is `HL:(BC)<A>` valid? (The text lists `rr:(BC)<A>` for rr = HL.)

#### WM-5: Index register used as work register (manual p. 33)
**Rule.** "Whenever one of these double-precision load or store macros uses a register pair as a work register, it is always the same as the index register pair." The form that lets the index register be destroyed (`<..., index>`) is more efficient. It is not really destroyed, only incremented by one, but programs must treat it as undefined (see XFR-6).
**Acceptance criteria.**
1. WHEN `rr:(DE)<A,DE>` is compiled THEN the assembler SHALL omit the final `DE-1:DE` that `rr:(DE)<A>` generates.
2. WHEN an indirect word load or store macro has a work register pair THEN that pair is the index register pair (p. 33); no form with another pair is defined.
**Open questions.** None. (The manual says that although the index register ends up incremented by one, its contents are to be treated as undefined.)

#### WM-6: Compound statement, increment by 1 (manual pp. 33-34)
**Rule.** "the MOL compiler treats an indirect load or store that is followed by an increment of the index register as a compound statement": the pair of adjacent statements is transformed into the form that destroys the index register.
**Forms.**
```
(HL):rr HL+1:HL        is transformed into   (HL):rr<HL>
(DE):rr<A> DE+1:DE     is transformed into   (DE):rr<A,DE>
(BC):rr<A> BC+1:BC     is transformed into   (BC):rr<A,BC>
HL:(HL)<A> HL+1:HL     is transformed into   HL:(HL)<A,HL>
rr:(HL) HL+1:HL        is transformed into   rr:(HL)<HL>
rr:(DE)<A> DE+1:DE     is transformed into   rr:(DE)<A,DE>
rr:(BC)<A> BC+1:BC     is transformed into   rr:(BC)<A,BC>
```
**Acceptance criteria.**
1. WHEN `(HL):DE HL+1:HL` is compiled THEN the assembler SHALL emit `94 35 86` (appendix p. 80).
2. WHEN `(HL):BC HL+1:HL` is compiled THEN the assembler SHALL emit `78 35 70`.
3. WHEN `(DE):HL<A> DE+1:DE` is compiled THEN the assembler SHALL emit `26 111 19 26 103`.
4. WHEN `(DE):BC<A> DE+1:DE` is compiled THEN the assembler SHALL emit `26 79 19 26 71`.
5. WHEN `(BC):DE<A> BC+1:BC` is compiled THEN the assembler SHALL emit `10 95 3 10 87`; `(BC):HL<A> BC+1:BC` -> `10 111 3 10 103`.
6. WHEN `HL:(HL)<A> HL+1:HL` is compiled THEN the assembler SHALL emit `124 117 35 119`.
7. WHEN `DE:(HL) HL+1:HL` is compiled THEN the assembler SHALL emit `115 35 114`; `BC:(HL) HL+1:HL` -> `113 35 112`.
8. WHEN `DE:(BC)<A> BC+1:BC` is compiled THEN the assembler SHALL emit `123 2 122 3 2`; `HL:(BC)<A> BC+1:BC` -> `125 2 124 3 2`.
9. WHEN `BC:(DE)<A> DE+1:DE` is compiled THEN the assembler SHALL emit `121 18 120 19 18`; `HL:(DE)<A> DE+1:DE` -> `125 18 124 19 18`.
**Open questions.** Compound forms for `(HL):HL<r>` are not listed (the manual excludes `(HL):HL`). Compound forms of the already-`<HL>` forms are not defined.

#### WM-7: Compound statement, increment by 2 (manual p. 34)
**Rule.** An indirect load or store followed by an increment by 2 of the index register is transformed into the destroying form plus one single increment.
**Forms.**
```
(HL):rr HL+2:HL        is transformed into   (HL):rr<HL> HL+1:HL
(DE):rr<A> DE+2:DE     is transformed into   (DE):rr<A,DE> DE+1:DE
(BC):rr<A> BC+2:BC     is transformed into   (BC):rr<A,BC> BC+1:BC
HL:(HL)<A> HL+2:HL     is transformed into   HL:(HL)<A,HL> HL+1:HL
rr:(HL) HL+2:HL        is transformed into   rr:(HL)<HL> HL+1:HL
rr:(DE)<A> DE+2:DE     is transformed into   rr:(DE)<A,DE> DE+1:DE
rr:(BC)<A> BC+2:BC     is transformed into   rr:(BC)<A,BC> BC+1:BC
```
**Generated code.** Appendix: `(HL):BC HL+2:HL` `[ 78 35 70 35 ]`; `(HL):DE HL+2:HL` `[ 94 35 86 35 ]`; `(BC):DE<A> BC+2:BC` `[ 10 95 3 10 87 3 ]`; `(BC):HL<A> BC+2:BC` `[ 10 111 3 10 103 3 ]`; `(DE):BC<A> DE+2:DE` `[ 26 79 19 26 71 19 ]`; `(DE):HL<A> DE+2:DE` `[ 26 111 19 26 103 19 ]`; `BC:(HL) HL+2:HL` `[ 113 35 112 35 ]`; `DE:(HL) HL+2:HL` `[ 115 35 114 35 ]`; `HL:(HL)<A> HL+2:HL` `[ 124 117 35 119 35 ]`; `DE:(BC)<A> BC+2:BC` `[ 123 2 122 3 2 3 ]`; `HL:(BC)<A> BC+2:BC` `[ 125 2 124 3 2 3 ]`; `BC:(DE)<A> DE+2:DE` `[ 121 18 120 19 18 19 ]`; `HL:(DE)<A> DE+2:DE` `[ 125 18 124 19 18 19 ]`.
**Acceptance criteria.**
1. WHEN `(HL):BC HL+2:HL` is compiled THEN the assembler SHALL emit `78 35 70 35`.
2. WHEN `(HL):DE HL+2:HL` is compiled THEN the assembler SHALL emit `94 35 86 35`.
3. WHEN `(BC):DE<A> BC+2:BC` is compiled THEN the assembler SHALL emit `10 95 3 10 87 3`.
4. WHEN `(DE):HL<A> DE+2:DE` is compiled THEN the assembler SHALL emit `26 111 19 26 103 19`.
5. WHEN `HL:(HL)<A> HL+2:HL` is compiled THEN the assembler SHALL emit `124 117 35 119 35`.
6. WHEN `DE:(BC)<A> BC+2:BC` is compiled THEN the assembler SHALL emit `123 2 122 3 2 3`.
7. WHEN `BC:(DE)<A> DE+2:DE` is compiled THEN the assembler SHALL emit `121 18 120 19 18 19`.
8. WHEN `HL:(DE)<A> DE+2:DE` is compiled THEN the assembler SHALL emit `125 18 124 19 18 19`.

#### WM-8: Other increments in the compound statement (manual p. 34)
**Rule.** "The increment value is not limited to a choice between 1 and 2. Any number greater than 0 will allow a correct transformation." The number can be expressed as a simple substitution string such as "TWO".
**Forms.**
```
(HL):DE HL+"THREE":HL;
HL:(BC)<A> BC+"ENTRYSIZE":BC;
```
**Acceptance criteria.**
1. WHEN `(HL):DE HL+"THREE":HL;` is compiled with THREE equated to 3 THEN the statement pair SHALL be transformed (any number greater than 0 allows a correct transformation).
2. WHEN `HL:(BC)<A> BC+"ENTRYSIZE":BC;` is compiled THEN the pair SHALL be transformed likewise.
**Open questions.** (a) What remains after the transformation for an increment n of 3 or more? For n = 1 nothing remains and for n = 2 one `+1` remains (WM-6, WM-7); the manual does not say that n-1 remains in general. (b) Is an increment of 0, or a quoted string that equates to 0, transformed? The manual says only "any number greater than 0".

#### WM-9: When the compound transformation does not apply (manual p. 34)
**Rule.** If a minus sign is used instead of the plus sign, no transformation occurs, "even if an equated symbol with a negative value is used". No transformation occurs unless the two statements are next to each other on the same line.
**Acceptance criteria.**
1. WHEN `(HL):DE HL-1:HL` is compiled THEN the assembler SHALL compile the two statements separately (`(HL):DE`, then `HL-1:HL`).
2. WHEN `(HL):DE HL-"X":HL` is compiled, even with X equated to a negative value THEN the assembler SHALL NOT transform it.
3. WHEN the load/store and the increment are on different lines (or another statement lies between them) THEN the assembler SHALL NOT transform.
**Open questions.** Is `HL+"NEG":HL` with NEG equated to a negative value transformed? The manual states the rule only for the minus sign.

#### WM-10: Chaining memory transfers (manual p. 34)
**Rule.** Load and store (memory transfer) instructions chain by the same simple rule as register transfers (XFR-9).
**Forms.**
```
STRING(8):A A:DELIM      can be reduced to   STRING(8):A:DELIM
ITEM:HL HL:LIST(2)       can be reduced to   ITEM:HL:LIST(2)
(HL):A A:(DE)            can be reduced to   (HL):A:(DE)
(HL):HL<B> HL:BC         can be reduced to   (HL):HL<B>:BC
A:BC BC:(HL) HL+2:HL     can be reduced to   A:BC:(HL) HL+2:HL
```
**Acceptance criteria.**
1. WHEN `STRING(8):A:DELIM` is compiled THEN it SHALL equal `STRING(8):A A:DELIM` (`58 *STRING+8` then `50 *DELIM`).
2. WHEN `ITEM:HL:LIST(2)` is compiled THEN it SHALL equal `ITEM:HL HL:LIST(2)` (`42 *ITEM` then `34 *LIST+2`).
3. WHEN `(HL):A:(DE)` is compiled THEN it SHALL equal `(HL):A A:(DE)` (`126 18`).
4. WHEN `(HL):HL<B>:BC` is compiled THEN it SHALL equal `(HL):HL<B> HL:BC`.
5. WHEN `A:BC:(HL) HL+2:HL` is compiled THEN it SHALL equal `A:BC BC:(HL) HL+2:HL`.
**Open questions.** The examples use `STRING(8)` and `LIST(2)` as direct addresses (outside `P(...)`). Are the subscripts of p. 31 valid on direct operands generally? The manual does not define it.

---

### Indexed load and store macros

#### IX-1: General indexed load (manual p. 35)
**Rule.** General indexed macros assume HL points to the base of a local storage area (for re-entrant routines). Each load or store generates 4 bytes even for a register pair; it calls an entry point in a special subroutine, so it is slower than the aligned forms. The offset is a one-byte displacement `BP(offset)` following the call.
**Forms.**
```
offset(HL):r    (r is A, B, C, D, E, H, L, BC, DE, or HL)
```
**Generated code.**
```
Examples            Expansions
CELL(HL):C          CALL('XILC') BP(CELL).
BCSAVE(HL):BC       CALL('XILBC') BP(BCSAVE).
```
Appendix p. 79: each of `offset(HL):A`, `:B`, `:C`, `:D`, `:E`, `:H`, `:L`, `:BC`, `:DE`, `:HL` is 4 bytes `[ 205 *'XILr' offset ]` where `'XILr'` is the entry name `XILA`, `XILB`, `XILC`, `XILD`, `XILE`, `XILH`, `XILL`, `XILBC`, `XILDE`, `XILHL` and `205` is the CALL opcode.
**Acceptance criteria.**
1. WHEN `CELL(HL):C` is compiled THEN the assembler SHALL emit `205`, the 16-bit address of the library entry `XILC` (low, high), then the one-byte offset of CELL.
2. WHEN `BCSAVE(HL):BC` is compiled THEN the assembler SHALL emit `205`, the address of `XILBC`, then the offset of BCSAVE.
3. WHEN the register is r THEN the entry name SHALL be `XIL` followed by the register name.
**Errors.** None tied to this rule by the manual.
**Open questions.** (a) Where are the subroutines `XIL*` defined, and how does the assembler resolve them (the manual says only that they are "entry points in a special subroutine")? (b) `BP(offset)` is a byte pointer (p. 20 defines `BP` as one byte per element) and the appendix shows `offset` as one byte. What happens when the offset exceeds 255? (c) Which registers do the subroutines preserve?

#### IX-2: General indexed store (manual p. 35)
**Rule.** Same conventions as IX-1; store of a register to the area addressed by HL plus offset.
**Forms.**
```
r:offset(HL)    (r is A, B, C, D, E, H, L, BC, DE, or HL)
```
**Generated code.**
```
Examples            Expansions
B:TALLY(HL)         CALL('XISB') BP(TALLY).
DE:ZERO(HL)         CALL('XISDE') BP(ZERO).
```
The appendix has no entries for the indexed stores. By analogy with IX-1 the entry names are `XIS` followed by the register.
**Acceptance criteria.**
1. WHEN `B:TALLY(HL)` is compiled THEN the assembler SHALL emit `205`, the address of `XISB` (low, high), then the offset of TALLY.
2. WHEN `DE:ZERO(HL)` is compiled THEN the assembler SHALL emit `205`, the address of `XISDE`, then the offset of ZERO.
**Open questions.** The appendix has no entry for these forms. Is the length 4 bytes, as the p. 35 text says for "the loads and stores" in general, and are the entry names `XIS` plus the register (the manual shows `XISB` and `XISDE` only)?

#### IX-3: General index calculation (manual p. 35)
**Rule.** `P(offset(HL)):rr` is the general index calculation: the expansions add the offset to HL. The expansions save and restore the other register pair (HL, or DE for the HL form) with the stack or a swap. They contain `HL+BC:HL` / `HL+DE:HL`, which affects FC only (p. 63: "The four instructions that add a register pair to HL affect only FC").
**Forms.**
```
P(offset(HL)):rr    (rr is BC, DE, or HL)
```
**Generated code.**
```
Examples            Expansions
P(CAT(HL)):BC       HL:STK P(CAT):BC HL+BC:HL
                     HL:STK/STK:HL STK:BC.
P(DOG(HL)):DE       HL:DE/DE:HL P(DOG):HL HL+DE:HL
                     HL:DE/DE:HL.
P(BASE(HL)):HL      DE:STK P(BASE):DE HL+DE:HL
                     STK:DE.
```
Appendix p. 74:
```
P(abs(HL)):BC             7 bytes  [ 229 1 *abs 9 227 193 ]
P(abs(HL)):DE             6 bytes  [ 235 33 *abs 25 235 ]
P(abs(HL)):HL             6 bytes  [ 213 17 *abs 25 209 ]
P(rel(abs)(HL)):BC        7 bytes  [ 229 1 *(rel+abs) 9 227 193 ]
P(rel(abs)(HL)):DE        6 bytes  [ 235 33 *(rel+abs) 25 235 ]
P(rel(abs)(HL)):HL        6 bytes  [ 213 17 *(rel+abs) 25 209 ]
```
**Acceptance criteria.**
1. WHEN `P(CAT(HL)):BC` is compiled THEN the assembler SHALL emit `229 1 lo hi 9 227 193` where lo,hi is the address of CAT.
2. WHEN `P(DOG(HL)):DE` is compiled THEN the assembler SHALL emit `235 33 lo hi 25 235`.
3. WHEN `P(BASE(HL)):HL` is compiled THEN the assembler SHALL emit `213 17 lo hi 25 209`.
4. WHEN the offset is `rel(abs)` (a relocatable plus an absolute subscript) THEN the 16-bit operand SHALL be rel+abs.
**Open questions.** The text and the appendix write the swaps differently: text `HL:STK/STK:HL` and `HL:DE/DE:HL`, appendix `STK:HL/HL:STK` and `DE:HL/HL:DE`. Both pairs name the same machine instruction (`227` and `235`, STK-6 and XFR-7), so the bytes agree. Is any difference intended? The text for `P(DOG(HL)):DE` also writes `HL:DE/DE:HL` where the appendix writes `DE:HL/HL:DE`.

#### IX-4: Aligned storage areas, prerequisites (manual p. 36)
**Rule.** The fast macros use no subroutine calls and generate 3 to 8 bytes of code. The storage area referenced must be no larger than 256 bytes and must be aligned on a 256-byte boundary so that H alone represents the base address. The `MT STORAGE` file allocates such "aligned buffers"; offsets into aligned buffers are defined following `LOCATION('DUMMY',256)`. Storage areas named DUMMY receive special treatment by the linker. An aligned buffer may also be created without MT STORAGE by defining a location other than DUMMY with an alignment value of 256. "It is the programmer's responsibility in either case to avoid using more than 256 bytes of the area."
**Acceptance criteria.**
1. WHEN offsets into an aligned buffer are defined THEN the manual says they "should be defined following the statement LOCATION('DUMMY',256)".
2. WHEN an aligned-form macro refers to an offset THEN the assembler SHALL use the offset as one byte (`offset` in the appendix entries, e.g. `[ 46 offset ... ]`); H alone holds the high byte of the base address.
3. WHEN an aligned area is larger than 256 bytes THEN the manual makes the programmer responsible; the assembler is not required to check it.
**Open questions.** (a) What is the "special treatment" the linker gives DUMMY storage areas? (b) What happens when an offset is above 255?

#### IX-5: Fast indexed load from an aligned area (manual p. 36)
**Rule.** `offset(H*)` addresses a location in an aligned buffer: the low byte of the address is the offset, H holds the high byte. The macro loads L with the offset and uses `(HL)`. L is the work register; it is changed (the second byte of a pair is reached with `L+1:L`).
**Forms.**
```
offset(H*): r<L>    (r is A, B, C, D, E, H, BC, or DE)
offset(H*):HL
offset(H*):L
```
**Generated code.**
```
Examples                Expansions
CELL(H*):C<L>          P(CELL):L (HL):C.
BCSAVE(H*):BC<L>       P(BCSAVE):L (HL):C L+1:L (HL):B.
BASE(H*):HL            P(BASE):L DE:STK (HL):E L+1:L (HL):D
                         DE:HL<DE> STK:DE.
```
Appendix pp. 79-80:
```
offset(H*):A<L>   3 bytes [ 46 offset 126 ]
offset(H*):B<L>   3 bytes [ 46 offset 70 ]
offset(H*):C<L>   3 bytes [ 46 offset 78 ]
offset(H*):D<L>   3 bytes [ 46 offset 86 ]
offset(H*):E<L>   3 bytes [ 46 offset 94 ]
offset(H*):H<L>   3 bytes [ 46 offset 102 ]
offset(H*):L      3 bytes [ 46 offset 110 ]
offset(H*):BC<L>  5 bytes [ 46 offset 78 44 70 ]
offset(H*):DE<L>  5 bytes [ 46 offset 94 44 86 ]
offset(H*):HL     8 bytes [ 46 offset 213 94 44 86 235 209 ]   offset:L DE:STK (HL):E L+1:L (HL):D DE:HL/HL:DE STK:DE
```
**Acceptance criteria.**
1. WHEN `CELL(H*):C<L>` is compiled THEN the assembler SHALL emit `46`, the offset of CELL, `78`.
2. WHEN `BCSAVE(H*):BC<L>` is compiled THEN the assembler SHALL emit `46 offset 78 44 70`.
3. WHEN `BASE(H*):HL` is compiled THEN the assembler SHALL emit `46 offset 213 94 44 86 235 209`.
4. WHEN `offset(H*):L` is compiled THEN the assembler SHALL emit `46 offset 110`.
5. WHEN `offset(H*):DE<L>` is compiled THEN the assembler SHALL emit `46 offset 94 44 86`.
6. WHEN `offset(H*):HL` or `offset(H*):L` is written THEN it takes no work-register list (as listed on p. 36).
**Open questions.** (a) In the `offset(H*):HL` expansion the text writes `DE:HL<DE>` and the appendix `DE:HL/HL:DE` (same byte `235`, XFR-7). Is any difference intended? (b) The manual shows a blank after the colon in `offset(H*): r<L>`. The transcription README says the font leaves a gap after every colon, so the statement has no blank.

#### IX-6: Fast indexed store to an aligned area (manual p. 36)
**Rule.** Store a literal n (0 to 255) or a register to an aligned area. L is loaded with the offset (`P(offset):L`) and is the work register; the examples also use `DE:STK ... STK:DE` to save DE when r is HL or L.
**Forms.**
```
n: offset(H*)<L>    (0 <= n <= 255)
r: offset(H*)<L>    (r is A, B, C, D, E, H, BC, DE, or HL)
```
**Generated code.**
```
Examples                Expansions
10:MARGIN(H*)<L>       P(MARGIN):L 10:(HL).
A:TALLY(H*)<L>         P(TALLY):L A:(HL).
BC:LIMIT(H*)<L>        P(LIMIT):L C:(HL) L+1:L B:(HL).
HL:BASE(H*)<L>         DE:STK L:E P(BASE):L
                         E:(HL) L+1:L H:(HL) STK:DE.
L:KEY(H*)<L>           DE:STK LE [sic: L:E] P(KEY):L E:(HL) STK:DE.
```
The appendix has no entry for these forms; no bytes are specified here beyond the sub-instructions (`P(offset(H*)):L` = `46 offset`; `n:(HL)` = `54 n`).
**Acceptance criteria.**
1. WHEN `10:MARGIN(H*)<L>` is compiled THEN the assembler SHALL expand it to `P(MARGIN):L 10:(HL)` (`46 off 54 10`).
2. WHEN `A:TALLY(H*)<L>` is compiled THEN the assembler SHALL expand it to `P(TALLY):L A:(HL)`.
3. WHEN `BC:LIMIT(H*)<L>` is compiled THEN the assembler SHALL expand it to `P(LIMIT):L C:(HL) L+1:L B:(HL)`.
4. WHEN `HL:BASE(H*)<L>` is compiled THEN the assembler SHALL expand it to `DE:STK L:E P(BASE):L E:(HL) L+1:L H:(HL) STK:DE`.
5. WHEN `L:KEY(H*)<L>` is compiled THEN the assembler SHALL expand it to `DE:STK L:E P(KEY):L E:(HL) STK:DE`.
6. WHEN n is outside 0 to 255 THEN the form is not defined (the manual gives `0 <= n <= 255`).
**Open questions.** (a) The scan prints `LE` in the `L:KEY(H*)<L>` expansion (the transcription adds `[sic: L:E]`). The reading `L:E` is the transcriber's; criterion 5 uses it. (b) The list of `r` is "A, B, C, D, E, H, BC, DE, or HL", without L, yet the examples use `L:KEY(H*)<L>`. Is `L` a valid source? (c) What is the expansion for r = D or E? The examples show expansions only for A, BC, HL, L and a literal.

#### IX-7: Fast index calculation for aligned areas (manual p. 36)
**Rule.** `P(offset(H*)):rr` loads the address (high byte H, low byte offset) into rr.
**Forms.**
```
P(offset(H*)): rr    (rr is BC, DE, or HL)
```
**Generated code.**
```
Examples                Expansions
P(LIMIT(H*)):DE        P(LIMIT):E H:D.
P(BASE(H*)):HL         P(BASE):L.
```
Appendix p. 74:
```
P(offset(H*)):BC    3 bytes [ 14 offset 68 ]   offset:C H:B
P(offset(H*)):DE    3 bytes [ 30 offset 84 ]   offset:E H:D
P(offset(H*)):HL    2 bytes [ 46 offset ]      offset:L
```
**Acceptance criteria.**
1. WHEN `P(LIMIT(H*)):DE` is compiled THEN the assembler SHALL emit `30 offset 84`.
2. WHEN `P(BASE(H*)):HL` is compiled THEN the assembler SHALL emit `46 offset`.
3. WHEN `P(offset(H*)):BC` is compiled THEN the assembler SHALL emit `14 offset 68`.
**Open questions.** None for the listed forms.

#### IX-8: Aligned-area usage examples (manual p. 37)
**Rule.** The macro in IX-7 is for use with the aligned load and store macros and when the data is larger than a word. It is assumed that H contains the high-order byte of the address of a work area aligned on 256, and that COUNTER and TABLE are defined in that area.
**Forms.**
```
P(COUNTER(H*)):L 1:(HL) HL+1:HL 0:(HL);
```
and
```
P(TABLE(H*)):L P(TABLEND-TABLE):C 0:A;
ZFILL  A:(HL) HL+1:HL C-1:C C/=0? /ZFILL;
```
**Acceptance criteria.**
1. WHEN `P(COUNTER(H*)):L 1:(HL) HL+1:HL 0:(HL);` is compiled THEN the assembler SHALL accept the line. Its last three statements give `54 1`, `35`, `54 0` (appendix `n:(HL)` p. 78; `HL+1:HL` = `35`, read off p. 76). The manual says "a simpler form can sometimes be substituted" for the macro.
2. WHEN `P(TABLE(H*)):L P(TABLEND-TABLE):C 0:A;` is compiled THEN the assembler SHALL accept `P(offset(H*)):L` and `P(TABLEND-TABLE):C`.
**Open questions.** (a) The examples use `P(COUNTER(H*)):L`, but the form list (p. 36) allows only BC, DE and HL for `P(offset(H*)):rr`. The appendix `P(offset(H*)):HL` is `offset:L` (`46 offset`). Is `P(label(H*)):L` a valid form, and does it give `46 offset`? (b) `C-1:C` and `C/=0? /ZFILL` belong to later chapters.

#### IX-9: Archaic indexed load (manual p. 37, "Historical Note")
**Rule.** Early re-entrant programs use archaic forms in which the programmer loads the offset into A. They need one more byte and destroy A, with little execution-time difference.
**Forms.**
```
offset: A (HL+A): r    (r is A, B, C, D, E, H, L, BC, DE, or HL)
```
(the manual's blanks are transcription gaps: written `P(offset):A (HL+A):r`.)
**Generated code.**
```
Examples                    Expansions
P(CELL):A (HL+A):C        P(CELL):A CALL('XLC').
P(BCSAVE):A (HL+A):BC     P(BCSAVE):A CALL('XLBC').
```
**Acceptance criteria.**
1. WHEN `(HL+A):C` is compiled THEN the assembler SHALL emit `205` and the address of entry `XLC` (16-bit, low/high).
2. WHEN `(HL+A):BC` is compiled THEN the assembler SHALL emit `205` and the address of entry `XLBC`.
3. WHEN `P(CELL):A` precedes it THEN `P(CELL):A` SHALL be compiled as in LS-6 (`62` and one byte).
**Open questions.** (a) The appendix has no entries for the archaic forms, so their bytes are only the `CALL` to `XL*`. Is the assembler to support them? (b) The form line shows `offset: A (HL+A): r` while the examples show two statements, `P(CELL):A` and `(HL+A):C`. Is `(HL+A):r` valid without a preceding `P(...):A`?

#### IX-10: Archaic indexed store (manual p. 37)
**Rule.** As IX-9 for stores; the register list is shorter.
**Forms.**
```
offset: A r: (HL+A)    (r is B, C, D, E, BC, or DE)
```
**Generated code.**
```
Examples                    Expansions
P(TALLY):A B:(HL+A)       P(TALLY):A CALL('XSB').
P(ZERO):A DE:(HL+A)       P(ZERO):A CALL('XSDE').
```
**Acceptance criteria.**
1. WHEN `B:(HL+A)` is compiled THEN the assembler SHALL emit `205` and the address of entry `XSB`.
2. WHEN `DE:(HL+A)` is compiled THEN the assembler SHALL emit `205` and the address of entry `XSDE`.
3. WHEN `A:(HL+A)`, `H:(HL+A)`, `L:(HL+A)` or `HL:(HL+A)` is written THEN it is not a defined form (r is B, C, D, E, BC, or DE only).
**Open questions.** As IX-9 (a) and (b). Which error is raised for a register outside the list?

---

### Stack operations

#### STK-1: Initializing the stack pointer (manual p. 38)
**Rule.** The programmer must set aside a stack area. In a stand-alone program the SP must be set before interrupts are enabled and before any call or other stack operation. For `STACK B.256;` the statement `P(STACK(257)):SP;` initializes the stack pointer. With an end label `STKEND B.0;` either `P(STACK(257)):SP;` or `P(STKEND(1)):SP;` works.
**Forms.**
```
P(STACK(257)):SP;
P(STKEND(1)):SP;
```
**Generated code.** Appendix p. 80: `P(s):SP` -> `s:SP` -> `[ 49 *s ]` (3 bytes); `P(s(offset)):SP` -> `[ 49 *(s+offset) ]`; `nn:SP` -> `[ 49 *nn ]`.
**Acceptance criteria.**
1. WHEN `P(STACK(257)):SP;` is compiled THEN the assembler SHALL emit `49` followed by the 16-bit value (address of STACK + 257), low then high.
2. WHEN `P(STKEND(1)):SP;` is compiled THEN the assembler SHALL emit `49` followed by (address of STKEND + 1).
3. WHEN `nn:SP` is compiled THEN the assembler SHALL emit `49 lo hi`.
**Open questions.** (a) The text calls the stack "a common 256-word stack" while the example is `STACK B.256` (256 bytes). (b) The initial value is the stack address plus 257, but the diagram on p. 41 labels 4352 (= 4096 + 256) "Bottom of stack (original SP)" and puts the return address at 4350-4351 (see STK-10).

#### STK-2: Machine instructions that address SP (manual p. 38)
**Rule.** Five machine instructions address SP directly. Forms and meaning:
**Forms.**
```
nn:SP        Initialize the stack pointer to the value nn.
HL:SP        Restore the stack pointer from HL.
HL+SP:HL     This is the only way to read the value of SP.
SP+1:SP      Move one byte below the top of the stack.
SP-1:SP      Return one byte back toward the top of the stack.
```
**Generated code.** (appendix p. 80) `HL+SP:HL` `[ 57 ]`; `HL:SP` `[ 249 ]`; `nn:SP` `[ 49 *nn ]`; `SP+1:SP` is `51` and `SP-1:SP` is `59` (from the entries `SP+2:SP` `[ 51 51 ]`, `SP-4:SP` `[ 59 59 59 59 ]`).
**Acceptance criteria.**
1. WHEN `HL+SP:HL` is compiled THEN the assembler SHALL emit `57`.
2. WHEN `HL:SP` is compiled THEN the assembler SHALL emit `249`.
3. WHEN `SP+1:SP` is compiled THEN the assembler SHALL emit `51`.
4. WHEN `SP-1:SP` is compiled THEN the assembler SHALL emit `59`.
**Open questions.** None.

#### STK-3: Additional SP forms from the compilation templates (manual p. 38)
**Rule.** The compilation templates provide `P(label):SP`, `P(label(offset)):SP`, `SP:HL` (expands to `0:HL HL+SP:HL`), `SP+n:SP` (expands to multiple increments), `SP-n:SP` (expands to multiple decrements).
**Forms.**
```
P(label):SP
P(label(offset)):SP
SP:HL        Expands to 0:HL HL+SP:HL.
SP+n:SP      Expands to multiple increments.
SP-n:SP      Expands to multiple decrements.
```
**Generated code.** Appendix pp. 80-81:
```
SP:HL        4 bytes  [ 33 *0 57 ]       0:HL HL+SP:HL
SP+2:SP      2 bytes  [ 51 51 ]          SP+1:SP SP+1:SP
SP-4:SP      4 bytes  [ 59 59 59 59 ]
SP+6:SP      6 bytes  [ 51 51 51 51 51 51 ]
```
**Acceptance criteria.**
1. WHEN `SP:HL` is compiled THEN the assembler SHALL emit `33 0 0 57`.
2. WHEN `SP+2:SP` is compiled THEN the assembler SHALL emit `51 51`.
3. WHEN `SP-4:SP` is compiled THEN the assembler SHALL emit `59 59 59 59`.
4. WHEN `SP+6:SP` is compiled THEN the assembler SHALL emit six `51` bytes.
5. WHEN `SP+n:SP` or `SP-n:SP` is compiled THEN the assembler SHALL emit the "multiple increments" or "multiple decrements" the manual describes (`SP+1:SP` = `51`, `SP-1:SP` = `59`); the appendix shows n = 2, 6 and 4 only.
**Open questions.** (a) Is the expansion always n repetitions, or does it change for large n (e.g. through `HL+SP:HL`)? (b) What are the limits on n, and is n = 0 or an equated name allowed? (c) `SP:HL` expands to `0:HL HL+SP:HL` (appendix `[ 33 *0 57 ]`).

#### STK-4: Push and pop instructions (manual p. 39)
**Rule.** Registers are saved with `r:STK` (push) and restored with `STK:r` (pop). `A:STK` saves A and the internal flags; `STK:A` restores A and the flags. `STK:A` is the only stack operation that affects the flags (p. 64: "None of the flags are affected by ... stack operations (except for STK:A)").
**Forms.**
```
A:STK   BC:STK   DE:STK   HL:STK     push
STK:A   STK:BC   STK:DE   STK:HL     pop
```
**Generated code.** (appendix p. 81)
```
A:STK   [ 245 ]    BC:STK  [ 197 ]    DE:STK  [ 213 ]    HL:STK  [ 229 ]
STK:A   [ 241 ]    STK:BC  [ 193 ]    STK:DE  [ 209 ]    STK:HL  [ 225 ]
```
**Acceptance criteria.**
1. WHEN `A:STK` is compiled THEN the assembler SHALL emit `245`; `BC:STK` -> `197`; `DE:STK` -> `213`; `HL:STK` -> `229`.
2. WHEN `STK:A` is compiled THEN the assembler SHALL emit `241`; `STK:BC` -> `193`; `STK:DE` -> `209`; `STK:HL` -> `225`.
3. WHEN a register other than A, BC, DE or HL (e.g. `B:STK`, `SP:STK`) is pushed or popped THEN it is not one of the forms listed on p. 39.
**Open questions.** Which error is raised for a register outside A, BC, DE, HL?

#### STK-5: Popped values and interrupts (manual p. 39)
**Rule.** After a value has been popped, it cannot be assumed that it still exists just above the new top of the stack unless interrupts are disabled. If and only if interrupts are disabled, the following sequences put the return address in BC and return. The faster form, which works all the time, is `STK:HL /HL;`. These are programming advice; the assembler must accept the statements.
**Forms.**
```
STK:BC SP-2:SP /(STK);
-2:HL HL+SP:HL (HL):BC<HL> RTN;
STK:HL /HL;
```
**Generated code.** `/(STK)` and `RTN` are both `[ 201 ]` and `/HL` is `[ 233 ]` (appendix p. 82).
**Acceptance criteria.**
1. WHEN `STK:BC SP-2:SP /(STK);` is compiled THEN the assembler SHALL emit `193 59 59 201` (`SP-2:SP` is two `SP-1:SP`; STK-3).
2. WHEN `-2:HL HL+SP:HL (HL):BC<HL> RTN;` is compiled THEN the assembler SHALL accept the line (`HL+SP:HL` is `57`; `(HL):BC<HL>` is `78 35 70`; `RTN` is `201`; for `-2:HL` see the open question).
3. WHEN `STK:HL /HL;` is compiled THEN the assembler SHALL emit `225 233`.
**Open questions.** What are the bytes of `-2:HL`? The appendix lists `-nn:de` (`[ 17 *-nn ]`) and `-P(s):HL` (`[ 33 *-s ]`) but no `-nn:HL`. (`/(STK)`, `RTN` and `/HL` are jump statements defined in a later chapter.)

#### STK-6: Swaps between a register pair and the top of the stack (manual p. 39)
**Rule.** The machine instruction `STK:HL/HL:STK` swaps HL with the top of the stack. MOL generalizes it to a complete set.
**Forms.**
```
Statements          Expansions
BC:STK/STK:BC     Same as STK:BC/BC:STK.
DE:STK/STK:DE     Same as STK:DE/DE:STK.
HL:STK/STK:HL     Same as STK:HL/HL:STK.
STK:HL/HL:STK     Machine instruction.
STK:DE/DE:STK     DE:HL/HL:DE STK:HL/HL:STK DE:HL/HL:DE.
STK:BC/BC:STK     STK:HL/HL:STK BC:STK STK:HL/HL:STK STK:BC
                     STK:HL/HL:STK.
```
**Generated code.** (appendix p. 81)
```
STK:HL/HL:STK   1 byte   [ 227 ]
HL:STK/STK:HL   1 byte   [ 227 ]
STK:DE/DE:STK   3 bytes  [ 235 227 235 ]
DE:STK/STK:DE   3 bytes  [ 235 227 235 ]
STK:BC/BC:STK   5 bytes  [ 227 197 227 193 227 ]
BC:STK/STK:BC   5 bytes  [ 227 197 227 193 227 ]
```
**Acceptance criteria.**
1. WHEN `STK:HL/HL:STK` or `HL:STK/STK:HL` is compiled THEN the assembler SHALL emit `227`.
2. WHEN `STK:DE/DE:STK` or `DE:STK/STK:DE` is compiled THEN the assembler SHALL emit `235 227 235`.
3. WHEN `STK:BC/BC:STK` or `BC:STK/STK:BC` is compiled THEN the assembler SHALL emit `227 197 227 193 227`.
4. WHEN a stack swap is executed THEN no flag SHALL be affected (p. 64).
**Open questions.** None.

#### STK-7: Chained stack transfers by the ordinary rules (manual p. 40)
**Rule.** Push and pop instructions can be chained by the general chaining rule (XFR-9).
**Forms.**
```
(HL):DE<HL>:STK     Move a word from memory to the stack.
STK:DE:STK          Restore DE but leave it on the stack.
HL:STK:BC           A slow way to do HL:BC.
```
**Acceptance criteria.**
1. WHEN `(HL):DE<HL>:STK` is compiled THEN it SHALL equal `(HL):DE<HL> DE:STK` (`94 35 86 213`).
2. WHEN `STK:DE:STK` is compiled THEN it SHALL equal `STK:DE DE:STK` (`209 213`).
3. WHEN `HL:STK:BC` is compiled THEN it SHALL equal `HL:STK STK:BC` (`229 193`).
**Open questions.** None.

#### STK-8: Comma chaining of pushes and pops (manual p. 40)
**Rule.** A series of pushes or pops can be chained using a comma rule unique to stack instructions (p. 40). `A,BC,DE,HL:STK` saves all the registers (and the flags); `STK:HL,DE,BC,A` restores them "in corresponding order". The manual gives no expansion of the comma form.
**Forms.**
```
A,BC,DE,HL:STK       Save all the registers (and the flags).
STK:HL,DE,BC,A       Restore them in corresponding order.
```
**Acceptance criteria.**
1. WHEN `A,BC,DE,HL:STK` is compiled THEN it SHALL equal `A:STK BC:STK DE:STK HL:STK` (`245 197 213 229`).
2. WHEN `STK:HL,DE,BC,A` is compiled THEN it SHALL equal `STK:HL STK:DE STK:BC STK:A` (`225 209 193 241`).
3. WHEN `STK:DE,HL HL:STK` is written THEN it SHALL equal `STK:DE STK:HL HL:STK` (`209 225 229`); it SHALL NOT be chained with the second statement (see XFR-9).
4. The equate chapter (p. 17) contains `Loadregs==STK:HL,DE,BC,A;`, which uses the same syntax.
**Open questions.** (a) The expansions in criteria 1 and 2 assume the list is taken left to right; this is inferred from the two examples being a matched save and restore. Is it right? (b) May a list repeat a register or contain `SP`?

#### STK-9: Balanced stack and OPTION(STACK) (manual p. 40)
**Rule.** The stack must remain balanced (pushes on entry matched by pops on exit). The assembler (compiler) with `OPTION(STACK)` in effect prints the stack depth "at the extreme right-hand side of each source statement line". Depth starts at zero and should be zero at the end. It is incremented by two for every push, decremented by two for every pop. When SP is incremented or decremented the depth changes in the opposite direction. "No change is made to the displayed stack depth when SP receives a new value."
**Acceptance criteria.**
1. WHEN `OPTION(STACK)` is in effect THEN the listing SHALL show the stack depth at the right of each source line.
2. WHEN a push is compiled (`A:STK`, `BC:STK`, `DE:STK`, `HL:STK`) THEN the depth SHALL increase by 2.
3. WHEN a pop is compiled THEN the depth SHALL decrease by 2.
4. WHEN `SP+1:SP` is compiled THEN the depth SHALL change downward; WHEN `SP-1:SP` is compiled THEN it SHALL change upward ("the stack depth changes in the opposite direction"; the amount is an open question).
5. WHEN `SP+n:SP` or `SP-n:SP` is compiled THEN the depth SHALL change in the opposite direction to SP.
6. WHEN SP is loaded with a new value (`nn:SP`, `HL:SP`, `P(label):SP`) THEN the displayed depth SHALL not change.
7. WHEN the program starts THEN the depth SHALL be zero.
8. WHEN `A,BC,DE,HL:STK` is compiled THEN the depth SHALL increase by 8 (four pushes).
**Open questions.** (a) By how much does the depth change for `SP+1:SP` and `SP-1:SP`: 1, or 2 as for a push? (b) Does a swap with the top of the stack change the depth? (c) Do `CALL` and `RTN` change the depth? (d) Which column is "the extreme right-hand side"? (e) What is printed at the end if the depth is not zero? The manual says only that it "should be zero at the end".

#### STK-10: Looking back into the stack (manual p. 41)
**Rule.** The example on p. 41 illustrates "the contrary storage allocation that the hardware requires for a stack" (the top of the stack has the smallest address). The example: an area of 256 bytes at 4096; SP initialized to 4353 (4096 + 257); `A,BC,DE,HL:STK` saved 8 bytes, so SP is 4342 and the return address (25603, for a CALL at 25600) lies at 4350 (low byte 3) and 4351 (high byte 100). The most efficient way to retrieve the return address is:
**Forms.**
```
8:HL HL+SP:HL;       Point HL to the return address.
(HL):DE<HL>:          Put the return address into DE.
```
**Generated code.** `8:HL` is the immediate `nn:HL` form (`33` lo hi); `HL+SP:HL` is `57`; `(HL):DE<HL>` is `94 35 86` (appendix p. 80).
**Acceptance criteria.**
1. WHEN `8:HL HL+SP:HL;` is compiled THEN the assembler SHALL emit `33 8 0 57`.
2. WHEN `(HL):DE<HL>` is compiled THEN the assembler SHALL emit `94 35 86`.
3. With SP = 4342, `8:HL HL+SP:HL` gives HL = 4350; `(HL):DE<HL>` loads E from 4350 (value 3) and D from 4351 (value 100): DE = 25603.
**Open questions.** (a) The second line of the example is `(HL):DE<HL>:` with a trailing colon and no destination. The transcription shows it that way (not marked `[sic]`), and the scan (p. 41) prints the colon. The comment beside it, "Put the return address into DE", agrees with `(HL):DE<HL>`. Is the colon a typo, or does the statement continue (as in `(HL):DE<HL>:STK`, p. 40)? The assembler must decide whether to reject or ignore it. (b) The text says SP is initialized to 4353 (4096 + 257), but the diagram marks 4352 as "Bottom of stack (original SP)" and shows the return address at 4350-4351 as "SP on entry". With SP at 4353 the manual does not say how the CALL arrives at 4350. Which numbers are intended? The assembler does not compute them. (c) The diagram carries handwritten marks (`SP +2`, `+2`) that are not part of the text.

### Notes on: logical, arithmetic, program flow, interrupts (manual pp. 42-61)


Sources: manual pp. 42-61 (PDF pp. 46-65), the condition-flags appendix (pp. 61-64), the error-message appendix (pp. 68-70) and the instruction-set appendix (pp. 71-99).

Conventions used below:
- "Decimal object code" is copied from the instruction-set appendix. `*s`, `*loop`, `*nn` mean a two-byte address/value field exactly as the appendix writes it; `n` is a one-byte literal. The appendix gives these in decimal.
- Lower-case `r`, `rr`, `b`, `c`, `d` in prototypes are placeholders (appendix p. 71: "b stands for any register from B to L"; prototype registers are never used for A and (HL)).
- `stmt` = a MOL statement or a parenthesised series of statements. `lexp` = a logical expression (flag test or comparison).
- "Error numbers" refer to the error-message appendix (E101-E122). The manual never says which error applies to most of the forms in these chapters; where it does not, the Errors section says so.

### Logical operations

#### LOG-1: Basic logical operations (manual p. 42)
**Rule.** The 8080 logical operations take place in the accumulator. The assembler SHALL accept the AND, inclusive OR and exclusive OR single-instruction forms below. The operators are `**` (AND), `+*` (inclusive OR), `-*` (exclusive OR); "each of them has an asterisk in the second position". `n` is a number between 0 and 255; `r` is A, B, C, D, E, H or L; the memory operand is `(HL)`.
**Forms.**
```
A**n:A      A**r:A      A**(HL):A
A+*n:A      A+*r:A      A+*(HL):A
A-*n:A      A-*r:A      A-*(HL):A
```
**Generated code.** One machine instruction each (decimal object code, appendix pp. 82-83):
```
A**n:A      230 n         A**C:A     161         A**(HL):A    166
A+*n:A      246 n         A+*C:A     177         A+*(HL):A    182
A-*n:A      238 n         A-*C:A     169         A-*(HL):A    174
```
(The appendix lists only the prototype `c`, which stands for any of B, C, D, E, H, L (appendix p. 71); the codes for the individual registers, and for `A` as the register operand, are not printed. See open questions.)
**Acceptance criteria.**
1. WHEN `A**n:A` is assembled with n = a literal 0-255 THEN the assembler SHALL emit 2 bytes: 230, n.
2. WHEN `A**C:A` is assembled THEN the assembler SHALL emit 1 byte: 161.
3. WHEN `A**(HL):A` is assembled THEN the assembler SHALL emit 1 byte: 166.
4. WHEN `A+*n:A` is assembled THEN the assembler SHALL emit 246 n; `A+*C:A` SHALL emit 177; `A+*(HL):A` SHALL emit 182.
5. WHEN `A-*n:A` is assembled THEN the assembler SHALL emit 238 n; `A-*C:A` SHALL emit 169; `A-*(HL):A` SHALL emit 174.
**Errors.** The manual names no error for an out-of-range n or an invalid register on these forms (E104, E111, E113 and E122 have generic wording; see open questions).
**Open questions.**
- What are the object codes of `A**r:A`, `A+*r:A`, `A-*r:A` for r = A, B, D, E, H, L? Only the prototype `c` is printed.
- What happens when n is outside 0-255?

#### LOG-2: Flags affected by logical operations (manual pp. 42, 63-64)
**Rule.** The manual documents which flags each logical statement affects. p. 42 table: AND (`**`) affects S, Z, P, C; inclusive OR (`+*`) affects S, Z, P, C; exclusive OR (`-*`) affects S, Z, A (auxiliary carry), P, C. p. 63: "All other logical instructions affect all the flags"; FC is always cleared; "auxiliary carry is set by ANDs and cleared by both ORs"; `0:A` (an exclusive OR) sets FZ and FP and clears the other three. `NOT(A):A` affects no flags. Shifts affect only FC (p. 42), see LOG-10.
**Acceptance criteria.**
1. This is documentation only; the manual states no assembler-visible behavior. The one statement whose flag effect is also a MOL form is `0:FC<F>` (ARI-17).
**Open questions.** The p. 42 table gives no A (auxiliary carry) for AND and inclusive OR, while p. 63 says ANDs set and ORs clear auxiliary carry. Which is correct? (Auxiliary carry is not testable by any MOL conditional, p. 61, so no statement depends on it except `DEC(A):A`, ARI-16.)

#### LOG-3: Basic shift instructions (manual p. 42)
**Rule.** The only shifts available are circular, right or left, with or without the carry flag. Shift instructions affect FC only. The shift operators are `<*` (left) and `>*` (right).
**Forms.**
```
A<*1:A          Rotate A left one position
A>*1:A          Rotate A right one position
A,FC<*1:FC,A    Rotate A and FC together left one position
FC,A>*1:A,FC    Rotate A and FC together right one position
```
**Generated code.** The appendix (p. 83) has entries for `A,FC<*1:FC,A` = 23 (1 byte) and `FC,A>*1:A,FC` = 31 (1 byte). It has no entry for `A<*1:A` or `A>*1:A`; it prints `A<*2:A` = 7 7 (expansion `A<*1:A A<*1:A`) and `A>*2:A` = 15 15 (expansion `A>*1:A A>*1:A`), from which `A<*1:A` = 7 and `A>*1:A` = 15 follow.
**Acceptance criteria.**
1. WHEN `FC,A>*1:A,FC` is assembled THEN the assembler SHALL emit 31.
2. WHEN `A,FC<*1:FC,A` is assembled THEN the assembler SHALL emit 23.
3. WHEN `A<*1:A` is assembled THEN the assembler SHALL emit 7 (implied by the appendix entry `A<*2:A` = 7 7, p. 83).
4. WHEN `A>*1:A` is assembled THEN the assembler SHALL emit 15 (implied by `A>*2:A` = 15 15, p. 83).
**Open questions.** None beyond the missing separate appendix entries noted above.

#### LOG-4: Simple shift macros (manual p. 43)
**Rule.** There are four macros that look like the four basic shifts "but with n substituted for 1". n SHALL be between 1 and 7. Each expands to n copies of the corresponding basic shift ("a series of like shift instructions in a single statement").
**Forms.**
```
A<*n:A           Rotate A left n positions
A>*n:A           Rotate A right n positions
A,FC<*n:FC,A     Rotate A and FC together left n positions
FC,A>*n:A,FC     Rotate A and FC together right n positions
```
(n is a number between 1 and 7)
**Generated code.**
```
Examples            Expansions
FC,A>*2:A,FC       FC,A>*1:A,FC FC,A>*1:A,FC.
A<*3:A             A<*1:A A<*1:A A<*1:A.
```
Appendix object code (p. 83): `A>*2:A` = 15 15; `FC,A>*3:A,FC` = 31 31 31; `A>*4:A` = 15 15 15 15; `A<*2:A` = 7 7; `A,FC<*3:FC,A` = 23 23 23; `A<*4:A` = 7 7 7 7.
**Acceptance criteria.**
1. WHEN `FC,A>*2:A,FC` is assembled THEN the assembler SHALL emit the expansion `FC,A>*1:A,FC FC,A>*1:A,FC` (bytes 31 31).
2. WHEN `A<*3:A` is assembled THEN the assembler SHALL emit `A<*1:A A<*1:A A<*1:A` (bytes 7 7 7).
3. WHEN `A>*2:A` is assembled THEN the assembler SHALL emit 15 15.
4. WHEN `FC,A>*3:A,FC` is assembled THEN the assembler SHALL emit 31 31 31.
5. WHEN `A>*4:A` is assembled THEN the assembler SHALL emit 15 15 15 15; `A<*4:A` SHALL emit 7 7 7 7; `A,FC<*3:FC,A` SHALL emit 23 23 23.
**Errors.** The manual states no error for n outside 1-7 (see open questions).
**Open questions.** What does the assembler do, and with which error number, when n is 0 or greater than 7?

#### LOG-5: Divide macros, general (manual p. 43)
**Rule.** Macros allow "any register or register pair to be divided by a power of two between 1 and 128". m SHALL be one of 2, 4, 8, 16, 32, 64, 128. "Larger divisors are inappropriate; a register transfer must be used to help synthesize divisions by a power of two greater than 128." The divide operator is `/`.
**Forms.**
```
A/m:A            Divide A by m
r/m:A            Divide r by m, result to A
r1/m:r2          Divide r1 by m, result to r2; saves A
r1/m:r2<A>       Divide r1 by m, result to r2; destroys A
rr/m:A           Divide rr by m, result to A
rr/2:r<A>        Divide rr by 2, result to r; destroys A
rr1/m:rr2        Divide rr1 by m, result to rr2; saves A
rr1/m:rr2<A>     Divide rr1 by m, result to rr2; destroys A
```
(Each m is 2, 4, 8, 16, 32, 64, or 128. Each r is A, B, C, D, E, H, L, or (HL). Each rr is BC, DE, or HL.)
**Acceptance criteria.**
1. WHEN a divide statement uses m in {2,4,8,16,32,64,128} and a form above THEN the assembler SHALL accept it.
2. WHEN a form is described as "destroys A" (it lists `<A>`) THEN A SHALL NOT be saved; WHEN a form is described as "saves A" (`r1/m:r2`, `rr1/m:rr2`) THEN the expansion SHALL save A with `A:STK` and restore it with `STK:A` (see the `B/2:C` and `bc/2:de` expansions in LOG-6, and `b/4:c` in LOG-7).
**Errors.** Not stated.
**Open questions.**
- Which error number applies when m is not 2, 4, 8, 16, 32, 64 or 128?
- The text says "a power of two between 1 and 128" but every form list gives m starting at 2. Is m = 1 valid?

#### LOG-6: Divide by 2 (manual pp. 43-44, 83-84)
**Rule.** The expansions printed on p. 44 divide by 2 as follows: byte forms use `0:FC<F>` then `FC,A>*1:A,FC`; register-pair forms rotate the high register then the low register with `FC,A>*1:A,FC`. The pair forms with a work register and a pair destination (`BC/2:DE<A>`, appendix `bc/2:de`) begin with `0:FC<F>`; `BC/2:A` and `BC/2:D<A>` (appendix `bc/2:A`, `bc/2:d<A>`) print no `0:FC<F>`.
**Generated code.**
```
Examples          Expansions
A/2:A            0:FC<F> FC,A>*1:A,FC.
B/2:A            B:A 0:FC<F> FC,A>*1:A,FC.
B/2:C            A:STK B:A 0:FC<F> FC,A>*1:A,FC A:C STK:A.
B/2:C<A>         B:A 0:FC<F> FC,A>*1:A,FC A:C.
BC/2:A           B:A FC,A>*1:A,FC C:A FC,A>*1:A,FC.
BC/2:D<A>        B:A FC,A>*1:A,FC C:A FC,A>*1:A,FC A:D.
BC/2:DE<A>       0:FC<F> B:A FC,A>*1:A,FC A:D C:A
                   FC,A>*1:A,FC A:E.
```
Appendix object code (pp. 83-84):
```
A/2:A             183 31                      (2 bytes)
b/2:A             120 183 31                  (b = B)
b/2:b             245 120 183 31 71 241
b/2:c             245 120 183 31 79 241
b/2:(HL)          245 120 183 31 119 241
(HL)/2:c          245 126 183 31 79 241
(HL)/2:(HL)       245 126 183 31 119 241
b/2:b<A>          120 183 31 71
b/2:c<A>          120 183 31 79
b/2:(HL)<A>       120 183 31 119
(HL)/2:c<A>       126 183 31 79
(HL)/2:(HL)<A>    126 183 31 119
bc/2:A            120 31 121 31
bc/2:d<A>         120 31 121 31 87
bc/2:de           245 183 120 31 87 121 31 95 241
bc/2:de<A>        183 120 31 87 121 31 95
```
Expansions for the appendix entries: `b/2:b` = `A:STK B:A 0:FC<F> FC,A>*1:A,FC A:B STK:A`; `bc/2:de` = `A:STK 0:FC<F> B:A FC,A>*1:A,FC A:D C:A FC,A>*1:A,FC A:E STK:A`; `bc/2:A` = `B:A FC,A>*1:A,FC C:A FC,A>*1:A,FC`.
**Acceptance criteria.**
1. WHEN `A/2:A` is assembled THEN the assembler SHALL emit `0:FC<F> FC,A>*1:A,FC` = 183 31.
2. WHEN `B/2:A` is assembled THEN it SHALL emit `B:A 0:FC<F> FC,A>*1:A,FC` = 120 183 31.
3. WHEN `B/2:C` is assembled THEN it SHALL emit `A:STK B:A 0:FC<F> FC,A>*1:A,FC A:C STK:A` = 245 120 183 31 79 241.
4. WHEN `B/2:C<A>` is assembled THEN it SHALL emit `B:A 0:FC<F> FC,A>*1:A,FC A:C` = 120 183 31 79.
5. WHEN `BC/2:A` is assembled THEN it SHALL emit `B:A FC,A>*1:A,FC C:A FC,A>*1:A,FC` = 120 31 121 31 (as printed, with no `0:FC<F>`; see open questions).
6. WHEN `BC/2:D<A>` is assembled THEN it SHALL emit `B:A FC,A>*1:A,FC C:A FC,A>*1:A,FC A:D` = 120 31 121 31 87.
7. WHEN `BC/2:DE<A>` is assembled THEN it SHALL emit `0:FC<F> B:A FC,A>*1:A,FC A:D C:A FC,A>*1:A,FC A:E` = 183 120 31 87 121 31 95.
8. WHEN `(HL)/2:(HL)` is assembled THEN it SHALL emit `A:STK (HL):A 0:FC<F> FC,A>*1:A,FC A:(HL) STK:A` = 245 126 183 31 119 241.
**Errors.** None stated.
**Open questions.** `BC/2:A` and `BC/2:D<A>` print no `0:FC<F>`, so the first rotation takes whatever FC holds. `BC/2:DE<A>` does print it. Is this intended, and does the assembler have to reproduce it as printed?

#### LOG-7: Divide by 4 (manual pp. 44, 84-85)
**Rule.** The printed expansions for m = 4: byte forms use two `FC,A>*1:A,FC` followed by `A**63:A`, with no `0:FC<F>`. Pair forms rotate high then low byte twice (the p. 44 and appendix expansions below); only `BC/4:DE<A>` (appendix `bc/4:de`, `bc/4:de<A>`) prints `0:FC<F>`, once before each of the two divisions.
**Generated code.**
```
Examples          Expansions
A/4:A            FC,A>*1:A,FC FC,A>*1:A,FC A**63:A.
B/4:A            B:A FC,A>*1:A,FC FC,A>*1:A,FC A**63:A.
B/4:C<A>         B:A FC,A>*1:A,FC FC,A>*1:A,FC A**63:A A:C.
B/4:C            A:STK B:A FC,A>*1:A,FC FC,A>*1:A,FC
                   A**63:A A:C.
BC/4:A<DE>       B:A FC,A>*1:A,FC A:D C:A FC,A>*1:A,FC A:E
                   D:A FC,A>*1:A,FC E:A FC,A>*1:A,FC.
BC/4:A           BC:STK B:A FC,A>*1:A,FC A:B C:A
                   FC,A>*1:A,FC A:C B:A FC,A>*1:A,FC C:A
                   FC,A>*1:A,FC STK:BC.
BC/4:D<A,B>      B:A FC,A>*1:A,FC A:B C:A FC,A>*1:A,FC A:D
                   B:A FC,A>*1:A,FC D:A FC,A>*1:A,FC A:D.
BC/4:DE<A>       0:FC<F> B:A FC,A>*1:A,FC A:D C:A
                   FC,A>*1:A,FC A:E 0:FC<F> D:A FC,A>*1:A,FC
                   A:D E:A FC,A>*1:A,FC A:E.
```
Appendix object code (pp. 84-85): `A/4:A` 31 31 230 63; `b/4:A` 120 31 31 230 63; `b/4:b` 245 120 31 31 230 63 71 241; `b/4:c` 245 120 31 31 230 63 79 241; `b/4:(HL)` 245 120 31 31 230 63 119 241; `(HL)/4:c` 245 126 31 31 230 63 79 241; `(HL)/4:(HL)` 245 126 31 31 230 63 119 241; `b/4:b<A>` 120 31 31 230 63 71; `b/4:c<A>` 120 31 31 230 63 79; `b/4:(HL)<A>` 120 31 31 230 63 119; `(HL)/4:c<A>` 126 31 31 230 63 79; `(HL)/4:(HL)<A>` 126 31 31 230 63 119. The object code of `bc/4:A` (12 bytes), `bc/4:A<de>` (10), `bc/4:d<A,b>` (11), `bc/4:(HL)<A,b>` (11), `bc/4:de` (16) and `bc/4:de<A>` (14) is cut off with "..." in the listing; the printed byte counts are given in parentheses.
**Acceptance criteria.**
1. WHEN `A/4:A` is assembled THEN the assembler SHALL emit `FC,A>*1:A,FC FC,A>*1:A,FC A**63:A` = 31 31 230 63.
2. WHEN `B/4:A` is assembled THEN it SHALL emit 120 31 31 230 63.
3. WHEN `B/4:C<A>` is assembled THEN it SHALL emit `B:A FC,A>*1:A,FC FC,A>*1:A,FC A**63:A A:C` = 120 31 31 230 63 79.
4. WHEN `B/4:C` is assembled THEN the code is unsettled: the p. 44 expansion ends at `A:C` (no `STK:A`); appendix `b/4:c` adds `STK:A` = 245 120 31 31 230 63 79 241 (8 bytes). See open questions.
5. WHEN `BC/4:A<DE>` is assembled THEN it SHALL emit the 10-instruction expansion above (appendix: 10 bytes).
6. WHEN `BC/4:A` is assembled THEN it SHALL emit the expansion above, beginning `BC:STK` and ending `STK:BC` (appendix: 12 bytes).
7. WHEN `BC/4:D<A,B>` is assembled THEN it SHALL emit the expansion above (appendix: 11 bytes).
8. WHEN `BC/4:DE<A>` is assembled THEN it SHALL emit the expansion above, with a `0:FC<F>` before each of the two divisions (appendix: 14 bytes).
**Errors.** None stated.
**Open questions.**
- The p. 44 expansion for `B/4:C` has `A:STK` but no `STK:A`; appendix `b/4:c` has both. Which one is correct? The other `A:STK` forms on p. 44 (`B/2:C`) end with `STK:A`.
- `BC/4:A<DE>` and `BC/4:D<A,B>` print no `0:FC<F>`, `BC/4:DE<A>` prints two. Is that intended?
- What are the expansions for m = 8, 16, 32, 64 and 128? None is printed.

#### LOG-8: Divide macros with extra work registers (manual p. 43)
**Rule.** More efficient forms exist at the cost of the programmer avoiding register conflicts. "These forms are not appropriate when m = 2, since the extra work registers are not needed then." The restrictions are as written.
**Forms.**
```
rr1/m:A<rr2>       (m /= 2;  rr1 /= rr2)
rr/m:r1<A,r2>     (m /= 2;  r1 /= r2;  r2 /= second register of rr)
```
**Generated code.** See the `BC/4:A<DE>` and `BC/4:D<A,B>` expansions in LOG-7. Appendix prototype names: `bc/4:A<de>`, `bc/4:d<A,b>`, `bc/4:(HL)<A,b>`.
**Acceptance criteria.**
1. WHEN `BC/4:A<DE>` is assembled THEN the assembler SHALL emit the expansion in LOG-7 (uses D and E as work registers).
2. WHEN `BC/4:D<A,B>` is assembled THEN the assembler SHALL emit the expansion in LOG-7.
**Errors.** The manual does not say what happens when the restrictions are violated (m = 2 with this form, rr1 = rr2, r1 = r2).
**Open questions.** What does the assembler do, and with which error number, when a restriction is violated? (`/=` is read as "not equal", as in `A/=n?` on p. 56.)

#### LOG-9: Chaining of logical operations (manual p. 44)
**Rule.** "Operator chaining is the collapsing of a series of arithmetic and logical instructions into a single statement." A logical instruction is eligible for chaining only if it (a) "must begin and end with A (not A,FC or FC,A)" and (b) "must involve one of the logical operators `**`, `+*`, `-*`, `<*`, or `>*`". Chained operations are compiled "from left to right, without any implied hierarchy". "Parentheses cannot be used in grouping sub-expressions. However, parentheses are valid where they are required to specify a constant expression such as "(CR*2)" or a memory reference such as (HL)." Division by a power of 2 is treated as an arithmetic operator for chaining purposes (see ARI-12).
**Forms and examples.**
```
A-1:A A**"MASK":A      can be reduced to     A-1**"MASK":A
A+*B:A A-*(HL):A       can be reduced to     A+*B-*(HL):A
A**15:A A<*4:A        can be reduced to     A**15<*4:A
```
**Generated code.** The chained form expands to the unchained sequence of statements, in left-to-right order.
**Acceptance criteria.**
1. WHEN `A-1**"MASK":A` is assembled THEN the assembler SHALL generate the same code as `A-1:A A**"MASK":A`.
2. WHEN `A+*B-*(HL):A` is assembled THEN it SHALL generate the same code as `A+*B:A A-*(HL):A` (the appendix prints no code for register B; for C the unchained codes are 177 and 174).
3. WHEN `A**15<*4:A` is assembled THEN it SHALL generate the same code as `A**15:A A<*4:A` (230 15 7 7 7 7).
4. WHEN a chain is evaluated THEN the assembler SHALL apply operators strictly left to right with no precedence.
5. WHEN a chain contains a parenthesised sub-expression that is not a constant expression or a memory reference such as (HL) THEN the assembler SHALL NOT accept it as a grouping.
6. WHEN a chained statement begins or ends with `A,FC` or `FC,A` THEN it is not eligible for chaining.
**Errors.** The manual names no error number for an ineligible chain.
**Open questions.** Exactly what is rejected, and with which message, for illegal chains; which of E104/E109/E113/E122 applies.

#### LOG-10: How shift instructions set FC (manual pp. 42, 63)
**Rule.** "Shift instructions affect FC only" (p. 42). "Shift instructions always copy a bit from the A register into FC" (p. 63). FC is set to 1 by a 9-bit shift (`A,FC<*1:FC,A`, `FC,A>*1:A,FC`) "if the bit discarded by the shift is a one-bit", by an 8-bit left shift (`A<*1:A`) "if result is odd", and by an 8-bit right shift (`A>*1:A`) "if result is negative". "In all other cases, a shift instruction sets FC to 0."
**Acceptance criteria.**
1. This is documentation only; the manual states no assembler-visible behavior. It explains why the divide macros (LOG-6, LOG-7) can use `FC,A>*1:A,FC` to carry a bit from the high byte into the low byte.
**Errors.** None.
**Open questions.** None.

### Arithmetic instructions

#### ARI-1: Basic arithmetic operations (manual p. 46)
**Rule.** Most arithmetic takes place in A or HL; increment and decrement can operate on any byte in storage and on any general register or register pair. The 8080 provides only addition and subtraction; "multiplication and division must be done either with MOL macros or with subroutine calls. Furthermore, in register pairs, even subtraction must be done with macros." The assembler SHALL accept the single-instruction forms below, where n is a number between 0 and 255, r is A, B, C, D, E, H or L, and rr is BC, DE, HL or SP ("where rr appears twice, the same register pair must appear in both positions").
**Forms.**
```
Addition        A+n:A      A+FC+n:A        Subtraction   A-n:A      A-FC-n:A
                A+r:A      A+FC+r:A                      A-r:A      A-FC-r:A
                A+(HL):A   A+FC+(HL):A                   A-(HL):A   A-FC-(HL):A

(HL)+1:(HL)     (HL)-1:(HL)
r+1:r           r-1:r
rr+1:rr         rr-1:rr
HL+rr:HL
```
Flags affected: add/subtract of A forms SZAPC; `(HL)+1:(HL)`, `(HL)-1:(HL)`, `r+1:r`, `r-1:r` SZAP (not FC); `rr+1:rr`, `rr-1:rr` none; `HL+rr:HL` C only.
**Generated code.** Decimal object code (appendix pp. 86-90 and p. 80):
```
A+n:A       198 n         A+C:A      129         A+(HL):A      134
A+FC+n:A    206 n         A+FC+C:A   137         A+FC+(HL):A   142
A-n:A       214 n         A-C:A      145         A-(HL):A      150
A-FC-n:A    222 n         A-FC-C:A   153         A-FC-(HL):A   158
(HL)+1:(HL) 52            (HL)-1:(HL) 53
B+1:B       4             B-1:B      5
BC+1:BC     3             BC-1:BC    11
HL+BC:HL    9             HL+DE:HL   25           HL+SP:HL      57
```
The appendix also prints `A+1:A` = 60 and `A-1:A` = 61 (pp. 86, 88). `HL+SP:HL` is listed with the stack operations (p. 80); `HL+BC:HL` and `HL+DE:HL` are on pp. 93-94.
**Acceptance criteria.**
1. WHEN `A+n:A` is assembled THEN the assembler SHALL emit 198 n; `A+FC+n:A` SHALL emit 206 n; `A-n:A` SHALL emit 214 n; `A-FC-n:A` SHALL emit 222 n.
2. WHEN `A+C:A` is assembled THEN it SHALL emit 129; `A+FC+C:A` 137; `A-C:A` 145; `A-FC-C:A` 153.
3. WHEN `A+(HL):A` is assembled THEN it SHALL emit 134; `A+FC+(HL):A` 142; `A-(HL):A` 150; `A-FC-(HL):A` 158.
4. WHEN `(HL)+1:(HL)` is assembled THEN it SHALL emit 52; `(HL)-1:(HL)` SHALL emit 53.
5. WHEN `B+1:B` is assembled THEN it SHALL emit 4; `B-1:B` SHALL emit 5.
6. WHEN `BC+1:BC` is assembled THEN it SHALL emit 3; `BC-1:BC` SHALL emit 11.
7. WHEN `HL+BC:HL` is assembled THEN it SHALL emit 9; `HL+DE:HL` 25; `HL+SP:HL` 57.
**Errors.** None stated for these forms.
**Open questions.**
- What are the object codes for the other registers and pairs (D, E, H, L, SP increments, etc.)? The appendix prints only prototypes (`b`, `c`, `bc`).
- What happens when different pairs appear on the two sides of `rr+1:rr`? The manual says the same pair "must appear in both positions" and names no error.

#### ARI-2: A+A:A and HL+HL:HL are invalid (manual pp. 46-47)
**Rule.** "There are two exceptions to the general syntax": `A+A:A` and `HL+HL:HL` are incorrect; the correct forms are `A*2:A` and `HL*2:HL`. Reason: a chained instruction such as `A+B+A:A` is ambiguous; "The correct form, A+B*2:A, is somewhat clearer."
**Generated code.** `A*2:A` = 135 (appendix p. 86); `HL*2:HL` = 41 (appendix p. 94).
**Acceptance criteria.**
1. WHEN `A*2:A` is assembled THEN the assembler SHALL emit 135.
2. WHEN `HL*2:HL` is assembled THEN the assembler SHALL emit 41.
3. WHEN `A+A:A` or `HL+HL:HL` is written THEN the assembler SHALL treat it as incorrect syntax (the manual calls it "Incorrect general form").
**Errors.** The manual does not give the error number for the incorrect form.
**Open questions.** Which error number is attached to `A+A:A` and `HL+HL:HL`?

#### ARI-3: General increment and decrement macros (manual p. 47)
**Rule.** The basic increment/decrement instructions are extended by macros so n may be greater than 1. n is "any number greater than 1". The printed expansions are a register transfer followed by single increments/decrements of the destination, except when the destination is A and the source is not (`C+2:A`, `(HL)-4:A`), where the expansion is a transfer into A and an immediate `A+n:A`/`A-n:A`. The manual states no general rule beyond these examples.
**Forms.**
```
r1+n:r2         Increment r1 by n, result to r2
r1-n:r2         Decrement r1 by n, result to r2
r+n:rr          Increment r by n, result to rr
r-n:rr          Decrement r by n, result to rr
rr1+n:rr2       Increment rr1 by n, result to rr2
rr1-n:rr2       Decrement rr1 by n, result to rr2
```
(Each n is any number greater than 1. Each r1 is A, B, C, D, E, H, L, or (HL). Each r2 is A, B, C, D, E, H, or L. Each rr is BC, DE, or HL.)
**Generated code.**
```
Examples        Expansions
A+1:B          A:B B+1:B
A+2:B          A:B B+1:B B+1:B
C+2:A          C:A A+2:A
(HL)-4:A       (HL):A A-4:A
D+3:D          D+1:D D+1:D D+1:D
D-2:E          D:E E-1:E E-1:E
A+3:BC         A:C 0:B BC+1:BC BC+1:BC BC+1:BC
HL+3:HL        HL+1:HL HL+1:HL HL+1:HL
DE-2:BC        D:B E:C BC-1:BC BC-1:BC
```
Appendix object code (pp. 86-91):
```
A+1:b      71 4            (A:B B+1:B)
A+2:b      71 4 4
c+n:A      121 198 n       (C:A A+n:A)
c+1:d      81 20           (C:D D+1:D)
c+2:d      81 20 20
b+2:b      4 4
b+3:b      4 4 4
(HL)+2:(HL) 52 52         (HL)+3:(HL) 52 52 52
(HL)+n:A   126 198 n
(HL)+1:c   78 12           (HL)+2:c  78 12 12
A-1:b      71 5            A-2:b  71 5 5
c-n:A      121 214 n       (HL)-n:A  126 214 n
c-1:d      81 21           c-2:d   81 21 21
b-2:b      5 5             b-3:b   5 5 5
(HL)-2:(HL) 53 53          (HL)-3:(HL) 53 53 53
(HL)-1:c   78 13           (HL)-2:c  78 13 13
A+1:bc     79 6 0 3        A+2:de   95 22 0 19 19     A+3:hl  111 38 0 35 35 35
b+1:bc     72 6 0 3        b+2:de   88 22 0 19 19     b+3:hl  104 38 0 35 35 35
A-1:bc     79 6 0 11       A-2:de   95 22 0 27 27     A-3:hl  111 38 0 43 43 43
b-1:bc     72 6 0 11       b-2:de   88 22 0 27 27     b-3:hl  104 38 0 43 43 43
bc+1:bc    3               bc+2:de  80 89 19 19       bc+3:hl 96 105 35 35 35
bc-1:bc    11              bc-2:de  80 89 27 27       bc-3:hl 96 105 43 43 43
```
**Acceptance criteria.**
1. WHEN `A+2:B` is assembled THEN the assembler SHALL emit `A:B B+1:B B+1:B` = 71 4 4.
2. WHEN `C+2:A` is assembled THEN it SHALL emit `C:A A+2:A`; the `A+2:A` part is the immediate add `A+n:A` = 198 2; total 121 198 2.
3. WHEN `(HL)-4:A` is assembled THEN it SHALL emit `(HL):A A-4:A` = 126 214 4.
4. WHEN `D+3:D` is assembled THEN it SHALL emit `D+1:D D+1:D D+1:D` (three increment instructions).
5. WHEN `D-2:E` is assembled THEN it SHALL emit `D:E E-1:E E-1:E` (D:E = the `b:c` transfer, then two decrements of E).
6. WHEN `A+3:BC` is assembled THEN it SHALL emit `A:C 0:B BC+1:BC BC+1:BC BC+1:BC`.
7. WHEN `HL+3:HL` is assembled THEN it SHALL emit `HL+1:HL HL+1:HL HL+1:HL` = 35 35 35.
8. WHEN `DE-2:BC` is assembled THEN it SHALL emit `D:B E:C BC-1:BC BC-1:BC`.
9. WHEN `A+2:DE` is assembled THEN it SHALL emit 95 22 0 19 19 (`A:E 0:D DE+1:DE DE+1:DE`); `A+3:HL` SHALL emit 111 38 0 35 35 35.
10. WHEN `BC+2:DE` is assembled THEN it SHALL emit 80 89 19 19; `BC-3:HL` SHALL emit 96 105 43 43 43.
**Errors.** None stated.
**Open questions.**
- The manual says n is "any number greater than 1", yet its first example is `A+1:B` and the appendix lists `A+1:b`, `c+1:d`. Is n = 1 valid for these forms?
- Is the immediate add used for every n when the destination is A (`c+n:A`, `(HL)+n:A` appear with a general n in the appendix)? What is the limit on n (above 255 for `A+n:A`, very large n for pairs)?

#### ARI-4: (HL) cannot be the result of an increment/decrement (manual p. 47)
**Rule.** "(HL) cannot be used as the result register in an increment or decrement statement unless it is used on both sides at once, in which case it reverts to one or more copies of the machine instruction."
**Acceptance criteria.**
1. WHEN `(HL)+2:(HL)` is assembled THEN the assembler SHALL emit `(HL)+1:(HL) (HL)+1:(HL)` = 52 52.
2. WHEN `(HL)-3:(HL)` is assembled THEN it SHALL emit 53 53 53.
3. WHEN `r+n:(HL)` or `r-n:(HL)` with r other than (HL) is written THEN the assembler SHALL treat it as invalid.
**Errors.** The manual does not state the error number (see open questions).
**Open questions.** Which error number applies to `X+n:(HL)` with X not (HL)? (The three-register forms in ARI-8 do take `(HL)` as a destination, e.g. `B-C:(HL)<A>`; the p. 47 sentence concerns increment/decrement statements.)

#### ARI-5: Increment/decrement of HL with a work register (manual pp. 47-48)
**Rule.** When HL is both origin and destination of a general increment or decrement, "a work register can be supplied in order to allow more efficient code". The work register is BC or DE. "The work register is used only if the value of n is 4 or more, because smaller values of n can be added or subtracted more efficiently with a series of increment or decrement instructions." For n >= 4 the assembler loads n (or -n for subtraction) into the work register and adds it to HL.
**Forms.**
```
HL+n:HL<rr>       Increment HL by n, using rr
HL-n:HL<rr>       Decrement HL by n, using rr
```
(Each n is any number greater than 1. Each rr is BC or DE.)
**Generated code.**
```
Examples          Expansions
HL+2:HL<DE>      HL+1:HL HL+1:HL
HL-3:HL<DE>      HL-1:HL HL-1:HL HL-1:HL
HL+4:HL<BC>      4:BC HL+BC:HL
HL-5:HL<DE>      -5:DE HL+DE:HL
```
Appendix object code: `HL+2:HL<DE>` 35 35; `HL-3:HL<DE>` 43 43 43; `HL+4:HL<BC>` 1 *4 9 (i.e. 1, low byte, high byte of 4, then 9); `HL-5:HL<DE>` 17 *-5 25.
**Acceptance criteria.**
1. WHEN `HL+2:HL<DE>` is assembled THEN the assembler SHALL emit 35 35.
2. WHEN `HL-3:HL<DE>` is assembled THEN it SHALL emit 43 43 43.
3. WHEN `HL+4:HL<BC>` is assembled THEN it SHALL emit `4:BC HL+BC:HL` (1, 4, 0, 9).
4. WHEN `HL-5:HL<DE>` is assembled THEN it SHALL emit `-5:DE HL+DE:HL` (17, then the 16-bit value -5, then 25).
**Errors.** None stated.
**Open questions.**
- What does `HL+4:HL` (no work register) expand to? Only n = 3 is shown (`HL+3:HL`, ARI-3).
- Is the work register preserved? The printed expansions contain no save or restore of BC/DE.

#### ARI-6: Multiplication by powers of two (manual p. 48)
**Rule.** Two simple macros extend `A*2:A` and `HL*2:HL`. m is 2, 4, 8, 16, 32, 64 or 128. The macro expands to log2(m) copies of `A*2:A` (or `HL*2:HL`).
**Forms.**
```
A*m:A        Multiply A by m
HL*m:HL      Multiply HL by m
```
**Generated code.**
```
Examples        Expansions
A*4:A          A*2:A A*2:A.
HL*16:HL       HL*2:HL HL*2:HL HL*2:HL HL*2:HL.
```
Appendix: `A*2:A` 135; `A*4:A` 135 135; `A*8:A` 135 135 135; `HL*2:HL` 41.
**Acceptance criteria.**
1. WHEN `A*4:A` is assembled THEN the assembler SHALL emit `A*2:A A*2:A` = 135 135.
2. WHEN `A*8:A` is assembled THEN it SHALL emit 135 135 135.
3. WHEN `HL*16:HL` is assembled THEN it SHALL emit `HL*2:HL` four times = 41 41 41 41.
4. WHEN `HL*2:HL` is assembled THEN it SHALL emit 41.
**Errors.** None stated.
**Open questions.** Error for m not in {2,4,...,128}.

#### ARI-7: Sign inversion (manual p. 48)
**Rule.** A register may be negated while it is being transferred to another register. The printed expansions use `NOT(A):A` followed by an increment. The manual's descriptions of these three forms read "Divide r by m, result to A" etc. (apparently copied from the divide table); they are shown as printed.
**Forms.**
```
-r:A             Divide r by m, result to A
-r1:r2<A>        Divide r1 by m, result to r2; destroys A
-rr1:rr2<A>      Divide rr1 by m, result to rr2; destroys A
```
**Generated code.**
```
Examples         Expansions
-B:A            B:A NOT(A):A A+1:A.
-B:C<A>         B:A NOT(A):A A:C C+1:C.
-BC:DE<A>       B:A NOT(A):A A:D C:A NOT(A):A A:E DE+1:DE.
```
Appendix: `-b:A` 120 47 60; `-b:c<A>` 120 47 79 12; `-bc:de<A>` 120 47 87 121 47 95 19. `NOT(A):A` = 47 (also written `°A:A`, appendix p. 72).
**Acceptance criteria.**
1. WHEN `-B:A` is assembled THEN the assembler SHALL emit `B:A NOT(A):A A+1:A` = 120 47 60.
2. WHEN `-B:C<A>` is assembled THEN it SHALL emit 120 47 79 12.
3. WHEN `-BC:DE<A>` is assembled THEN it SHALL emit `B:A NOT(A):A A:D C:A NOT(A):A A:E DE+1:DE` = 120 47 87 121 47 95 19.
**Errors.** None stated.
**Open questions.** The manual's descriptions of these forms say "Divide ... by m", which does not match the examples; the examples are followed. Which registers may r, r1, r2, rr1, rr2 be? The manual gives no list for this table.

#### ARI-8: Three-register addition and subtraction (manual p. 49)
**Rule.** "Addition and subtraction ... always use either A or HL as the accumulator." The assembler SHALL accept the three-operand forms below with work register `<A>`. Each r is A, B, C, D, E, H, L, or (HL); each rr is BC, DE, or HL. Subtraction of a register pair from a register pair (and of a byte from a pair) is by macro.
**Forms.**
```
r1+r2:r3<A>
r1+r2:rr<A>
rr1+r:rr2<A>
r+rr1:rr2<A>
rr1+rr2:rr3<A>

r1-r2:r3<A>
r1-r2:rr<A>
rr1-r:rr2<A>
rr1-rr2:rr3<A>
```
**Generated code.**
```
Examples            Expansions
B-C:D<A>           B:A A-C:A A:D.
B-C:(HL)<A>        B:A A-C:A A:(HL).
B-(HL):D<A>        B:A A-(HL):A A:D.
(HL)-C:D<A>        (HL):A A-C:A A:D.
B+C:DE<A>          B:A A+C:A A:E 0:A A+FC+0:A A:D.
B-C:DE<A>          B:A A-C:A A:E 0:A A+FC+0:A A:D.
A+BC:DE<A>         A+C:A A:E B:A A+FC+0:A A:D.
H+BC:DE<A>         H:A A+C:A A:E B:A A+FC+0:A A:D.
(HL)+BC:DE<A>      (HL):A A+C:A A:E B:A A+FC+0:A A:D.
BC+(HL):DE<A>      (HL):A A+C:A A:E B:A A+FC+0:A A:D.
BC+H:DE<A>         H:A A+C:A A:E B:A A+FC+0:A A:D.
BC+A:DE<A>         A+C:A A:E B:A A+FC+0:A A:D.
BC-A:DE<A>         NOT(A):A A+C:A A:E B:A A+FC+255:A A:D
                     DE+1:DE.
```
Appendix object code (pp. 91-94):
```
b+c:d<A>          120 129 87              b+c:(HL)<A>       120 129 119
b+(HL):d<A>       120 134 87              b+(HL):(HL)<A>    120 134 119
(HL)+c:d<A>       126 129 87              (HL)+c:(HL)<A>    126 129 119
(HL)+(HL):d<A>    126 134 87              (HL)+(HL):(HL)<A> 126 134 119
b-c:d<A>          120 145 87              b-c:(HL)<A>       120 145 119
b-(HL):d<A>       120 150 87              b-(HL):(HL)<A>    120 150 119
(HL)-c:d<A>       126 145 87              (HL)-c:(HL)<A>    126 145 119
b+c:de<A>         120 129 95 175 206 0 87
b+(HL):de<A>      120 134 95 175 206 0 87
(HL)+c:de<A>      126 129 95 175 206 0 87
(HL)+(HL):de<A>   126 134 95 175 206 0 87
b-c:de<A>         120 145 95 175 206 0 87
b-(HL):de<A>      120 150 95 175 206 0 87
(HL)-c:de<A>      126 145 95 175 206 0 87
A+bc:de<A>        129 95 120 206 0 87
h+bc:de<A>        124 129 95 120 206 0 87
(HL)+bc:de<A>     126 129 95 120 206 0 87
bc+A:de<A>        129 95 120 206 0 87
bc+h:de<A>        124 129 95 120 206 0 87
bc+(HL):de<A>     126 129 95 120 206 0 87
bc-A:de<A>        47 129 95 120 206 255 87 19
bc-h:de<A>        124 47 129 95 120 206 255 87 19
bc-(HL):de<A>     126 47 129 95 120 206 255 87 19
bc-de:hl<A>       121 147 111 120 154 103     (C:A A-E:A A:L B:A A-FC-D:A A:H)
hl+de:BC<A>       125 131 79 124 138 71       (L:A A+E:A A:C H:A A+FC+D:A A:B)
hl-de:bc<A>       125 147 79 124 154 71       (L:A A-E:A A:C H:A A-FC-D:A A:B)
```
**Acceptance criteria.**
1. WHEN `B-C:D<A>` is assembled THEN the assembler SHALL emit `B:A A-C:A A:D` = 120 145 87.
2. WHEN `B-C:(HL)<A>` is assembled THEN it SHALL emit `B:A A-C:A A:(HL)` = 120 145 119.
3. WHEN `B-(HL):D<A>` is assembled THEN it SHALL emit `B:A A-(HL):A A:D` = 120 150 87.
4. WHEN `(HL)-C:D<A>` is assembled THEN it SHALL emit `(HL):A A-C:A A:D` = 126 145 87.
5. WHEN `B+C:DE<A>` is assembled THEN it SHALL emit `B:A A+C:A A:E 0:A A+FC+0:A A:D` = 120 129 95 175 206 0 87.
6. WHEN `B-C:DE<A>` is assembled THEN it SHALL emit `B:A A-C:A A:E 0:A A+FC+0:A A:D` = 120 145 95 175 206 0 87.
7. WHEN `A+BC:DE<A>` is assembled THEN it SHALL emit `A+C:A A:E B:A A+FC+0:A A:D` = 129 95 120 206 0 87.
8. WHEN `H+BC:DE<A>` is assembled THEN it SHALL emit `H:A A+C:A A:E B:A A+FC+0:A A:D` = 124 129 95 120 206 0 87.
9. WHEN `(HL)+BC:DE<A>` or `BC+(HL):DE<A>` is assembled THEN it SHALL emit `(HL):A A+C:A A:E B:A A+FC+0:A A:D` = 126 129 95 120 206 0 87.
10. WHEN `BC+H:DE<A>` is assembled THEN it SHALL emit the same code as `H+BC:DE<A>` = 124 129 95 120 206 0 87.
11. WHEN `BC+A:DE<A>` is assembled THEN it SHALL emit `A+C:A A:E B:A A+FC+0:A A:D` = 129 95 120 206 0 87.
12. WHEN `BC-A:DE<A>` is assembled THEN it SHALL emit `NOT(A):A A+C:A A:E B:A A+FC+255:A A:D DE+1:DE` = 47 129 95 120 206 255 87 19.
13. WHEN `BC-H:DE<A>` is assembled THEN it SHALL emit `H:A NOT(A):A A+C:A A:E B:A A+FC+255:A A:D DE+1:DE` = 124 47 129 95 120 206 255 87 19.
14. WHEN `HL+DE:BC<A>` is assembled THEN it SHALL emit `L:A A+E:A A:C H:A A+FC+D:A A:B` = 125 131 79 124 138 71.
15. WHEN `BC-DE:HL<A>` is assembled THEN it SHALL emit `C:A A-E:A A:L B:A A-FC-D:A A:H` = 121 147 111 120 154 103.
**Errors.** None stated for malformed three-register forms.
**Open questions.**
- The expansions of `B+C:DE<A>` (p. 49) and `B-C:DE<A>`, and the appendix entries `b+c:de<A>`, `b-c:de<A>` (p. 91-92), use `0:A A+FC+0:A` for the high byte. `0:A` is an exclusive OR (p. 63), and "logical operations always clear FC" (p. 63). Does the carry of the low-byte add or subtract still reach `A+FC+0:A`? Also, the subtraction case uses `A+FC+0` where `BC-A:DE` uses `A+FC+255`. Is this as intended?
- `(HL)` appears as an operand and as a destination r3 in the byte forms, but not in the pair forms. Whether `(HL)` may appear in both source positions (the appendix shows `(HL)+(HL):d<A>`) is shown only for byte forms.
- The forms `r+rr1:rr2<A>` and `rr1+rr2:rr3<A>` include `r+rr1`; `r-rr:rr<A>` is not listed (subtraction of a pair from a byte).
- The manual prints `bc+A:de<A>` and `A+bc:de<A>` with the same code. For `(HL)` as the byte operand on either side of a pair, both orders are printed. Is `rr1-r:rr2<A>` the only subtraction form with the pair first (`r-rr:rr<A>` is not listed)?

#### ARI-9: Addition and subtraction saving A (manual p. 49)
**Rule.** "In a few cases, no work register is needed." The forms `rr1+r:rr2` and `rr1-r:rr2` (no `<A>`) are "slightly less efficient" and save/restore A with `A:STK`/`STK:A`.
**Forms.**
```
rr1+r:rr2
rr1-r:rr2
```
**Generated code.**
```
Examples            Expansions
BC+A:DE            A:STK A+C:A A:E B:A A+FC+0:A A:D STK:A.
BC+H:DE            A:STK H:A A+C:A A:E B:A A+FC+0:A A:D STK:A.
BC-A:DE            A:STK NOT(A):A A+C:A A:E B:A A+FC+255:A
                     A:D DE+1:DE STK:A.
```
Appendix: `bc+A:de` 245 129 95 120 206 0 87 241; `bc+h:de` 245 124 129 95 120 206 0 87 241; `bc+(HL):de` 245 126 129 95 120 206 0 87 241; `bc-A:de` 245 47 129 95 120 206 255 87 19 ... (truncated in the transcription); `bc-h:de` and `bc-(HL):de` similarly begin 245 124 47 ... and 245 126 47 ....
**Acceptance criteria.**
1. WHEN `BC+A:DE` is assembled THEN the assembler SHALL emit `A:STK A+C:A A:E B:A A+FC+0:A A:D STK:A` = 245 129 95 120 206 0 87 241.
2. WHEN `BC+H:DE` is assembled THEN it SHALL emit 245 124 129 95 120 206 0 87 241.
3. WHEN `BC-A:DE` is assembled THEN it SHALL emit `A:STK NOT(A):A A+C:A A:E B:A A+FC+255:A A:D DE+1:DE STK:A`.
**Errors.** None stated.
**Open questions.** None. (The appendix object code of `bc-A:de` (10 bytes), `bc-h:de` (11) and `bc-(HL):de` (11), p. 93, is cut off with "..." in the listing; the expansions are printed in full.)

#### ARI-10: Efficient register-pair addition and subtraction (manual p. 49)
**Rule.** "When adding two register pairs to produce a result in either DE or HL, more efficient code can be generated without using the work register. The same code is generated for either form, but the preferred forms are the ones without <A> appended."
**Forms.**
```
rr1+rr2:rr3         (rr3 is either DE or HL)
rr1-rr2:rr3        (rr3 is either DE or HL)
```
**Generated code.** Appendix: `BC+DE:HL<A>` = 96 105 25 (`B:H C:L HL+DE:HL`), the same code as `BC+DE:HL` in ARI-11; `bc-de:hl<A>` = 121 147 111 120 154 103; `hl+de:BC<A>` = 125 131 79 124 138 71; `hl-de:bc<A>` = 125 147 79 124 154 71 (see ARI-8).
**Acceptance criteria.**
1. WHEN `BC+DE:HL<A>` is assembled THEN the assembler SHALL emit the same code as `BC+DE:HL`: 96 105 25.
2. WHEN `rr1+rr2:rr3` is written with rr3 DE or HL, with or without `<A>`, THEN the assembler SHALL produce the same code.
**Errors.** None stated.
**Open questions.**
- What does `BC-DE:HL` (without `<A>`) expand to? The p. 49 form list includes `rr1-rr2:rr3` without `<A>`, but the only subtraction entries printed are with `<A>`, and `bc-de:hl<A>` is a six-instruction sequence through A (appendix p. 94), which contradicts "the same code is generated for either form".
- The same appendix page prints `hl+de:BC<A>` (destination BC), although the efficient-form line says rr3 is DE or HL. Is the efficient form used there?

#### ARI-11: The twelve register-pair additions (manual p. 50)
**Rule.** "There are twelve specific statements in this category" (register-pair addition to DE or HL). "We have already seen four of them, because they correspond to machine instructions" (`BC+HL:HL`, `DE+HL:HL`, `HL+BC:HL`, `HL+DE:HL`).
**Generated code.**
```
Statements          Expansions
BC+DE:DE           DE:HL/HL:DE HL+BC:HL DE:HL/HL:DE.
BC+DE:HL           B:H C:L HL+DE:HL.
BC+HL:DE           H:D L:E HL+BC:HL DE:HL/HL:DE.
BC+HL:HL           HL+BC:HL.
DE+BC:DE           DE:HL/HL:DE HL+BC:HL DE:HL/HL:DE.
DE+BC:HL           D:H E:L HL+BC:HL.
DE+HL:DE           DE:HL/HL:DE HL+DE:HL DE:HL/HL:DE.
DE+HL:HL           HL+DE:HL.
HL+BC:DE           H:D L:E HL+BC:HL DE:HL/HL:DE.
HL+BC:HL           HL+BC:HL.
HL+DE:DE           DE:HL/HL:DE HL+DE:HL DE:HL/HL:DE.
HL+DE:HL           HL+DE:HL.
```
Appendix object code (p. 93): `BC+DE:DE` 235 9 235; `BC+DE:HL` 96 105 25; `BC+HL:DE` 84 93 9 235; `BC+HL:HL` 9; `DE+BC:DE` 235 9 235; `DE+BC:HL` 98 107 9; `DE+HL:DE` 235 25 235; `DE+HL:HL` 25; `HL+BC:DE` 84 93 9 235; `HL+BC:HL` 9; `HL+DE:DE` 235 25 235; `HL+DE:HL` 25.
**Acceptance criteria.** One per row above: WHEN the statement is assembled THEN the assembler SHALL emit the listed bytes. In particular: `BC+DE:DE` -> 235 9 235; `BC+DE:HL` -> 96 105 25; `BC+HL:DE` -> 84 93 9 235; `BC+HL:HL` -> 9; `DE+BC:DE` -> 235 9 235; `DE+BC:HL` -> 98 107 9; `DE+HL:DE` -> 235 25 235; `DE+HL:HL` -> 25; `HL+BC:DE` -> 84 93 9 235; `HL+BC:HL` -> 9; `HL+DE:DE` -> 235 25 235; `HL+DE:HL` -> 25.
**Errors.** None stated.
**Open questions.** None of the twelve is a subtraction; the equivalent subtractions are not listed (see ARI-10).

#### ARI-12: Chained arithmetic operations (manual pp. 50-51)
**Rule.** "Arithmetic operations are chained in the same way [as logical operations]." Chained operations are compiled left to right; parentheses cannot be used to group subexpressions, but are valid for a constant expression such as "(CR*256+LF)" or a memory reference such as (HL). "Arithmetic and logical operations may be chained together." The chain expands to the unchained statements.
**Examples.**
```
A*4:A A+B:A              can be reduced to    A*4+B:A
HL*4:HL HL+DE:HL         can be reduced to    HL*4+DE:HL
A/16:A A+B:A A-(HL):A   can be reduced to    A/16+B-(HL):A
```
**Acceptance criteria.**
1. WHEN `A*4+B:A` is assembled THEN the assembler SHALL emit the code for `A*4:A A+B:A`.
2. WHEN `HL*4+DE:HL` is assembled THEN it SHALL emit the code for `HL*4:HL HL+DE:HL` (`HL*2:HL HL*2:HL HL+DE:HL` = 41 41 25).
3. WHEN `A/16+B-(HL):A` is assembled THEN it SHALL emit the code for `A/16:A A+B:A A-(HL):A`.
4. WHEN a chain mixes arithmetic and logical operators THEN the assembler SHALL accept it (LOG-9).
**Errors.** None stated.
**Open questions.** None additional; see ARI-13 and ARI-14.

#### ARI-13: Eligibility for arithmetic chaining (manual p. 51)
**Rule.** "In order to be eligible for chaining, an arithmetic instruction must begin and end with an accumulator, either A or HL; must involve one of the arithmetic operators +, -, *, or /; cannot include the carry flag, as in A+FC+B:A or A-FC-255:A; must not use a work register." "Statements using work registers cannot be chained." The manual calls chaining on HL "unrestricted" (p. 50), though a chained HL operation may use A internally (ARI-14). Logical chaining is simpler "merely because the logical operations do not affect HL or use work registers" (p. 51).
**Acceptance criteria.**
1. WHEN a statement begins and ends with A or with HL, uses `+`, `-`, `*` or `/`, mentions no `FC` and has no `<...>` work register THEN the assembler SHALL accept it as chainable.
2. WHEN a chain would include `FC` (e.g. `A+FC+B:A`) THEN the statement SHALL NOT be treated as a chain.
3. WHEN a statement uses a work register THEN it SHALL NOT be chained.
**Errors.** None stated.
**Open questions.** Which error is produced when an ineligible statement is written as a chain.

#### ARI-14: Chained operations on HL (manual p. 50)
**Rule.** Chained operations on HL may use A internally: "Three of the operations in that example (adding A, dividing by 2, and subtracting BC) use A; so A is saved and restored three times." The manual's recommendation for efficiency is separate statements with work registers.
**Generated code.**
```
Examples            Expansions
HL-A*16+3:HL       A:STK NOT(A):A A+L:A A:L FNC? (H-1:H)
                     HL+1:HL STK:A HL*2:HL HL*2:HL HL*2:HL
                     HL*2:HL HL+1:HL HL+1:HL HL+1:HL

HL*2+A/2-BC:HL     HL*2:HL A:STK A+L:A A:L FC? (H+1:H)
                     STK:A A:STK 0:FC<F> H:A FC,A>*1:A,FC
                     A:H L:A FC,A>*1:A,FC A:L STK:A A:STK
                     L:A A-C:A A:L H:A A-FC-B:A A:H STK:A
```
More efficient separate form:
```
HL*2:HL A:STK HL+A:HL<A> HL/2:HL<A> HL-BC:HL<A> STK:A
```
**Acceptance criteria.**
1. WHEN `HL-A*16+3:HL` is assembled THEN the assembler SHALL emit the first expansion above, character for character as instructions, in order.
2. WHEN `HL*2+A/2-BC:HL` is assembled THEN it SHALL emit the second expansion above.
3. WHEN `HL+BC*4+3:HL` is assembled THEN it SHALL emit `HL+BC:HL HL*2:HL HL*2:HL HL+1:HL HL+1:HL HL+1:HL` (appendix p. 64 caveat).
**Errors.** None stated.
**Open questions.**
- The expansions imply forms `HL+A:HL`, `HL-A:HL`, `HL/2:HL`, `HL-BC:HL`, `HL-n:HL` and `HL+n:HL` that are not specified individually in these chapters (e.g. `HL+A:HL<A>` and `HL/2:HL<A>` appear only in the "more efficient" statement).
- The first example's expansion contains `FNC? (H-1:H)` for the borrow; the exact byte encoding of this inline conditional (a skip over `H-1:H`) is not printed.
- The first example's expansion adds `L` to the negated A with `A+L:A` and then conditionally decrements H on FNC; the second does `FC? (H+1:H)`; the rule that generates these is not stated.

#### ARI-15: Caveat on chained HL increments (manual p. 64)
**Rule.** "Chained operations on HL that include literal numbers can generate increment or decrement instructions that surprise the user by not affecting the carry flag." In `HL+BC*4+3:HL` the three increments for +3 do not affect FC; "The only flag affected is FC, which is set by the last true addition instruction (HL*2:HL)."
**Generated code.** `HL+BC*4+3:HL` generates `HL+BC:HL HL*2:HL HL*2:HL HL+1:HL HL+1:HL HL+1:HL`.
**Acceptance criteria.**
1. WHEN `HL+BC*4+3:HL` is assembled THEN the assembler SHALL emit `HL+BC:HL HL*2:HL HL*2:HL HL+1:HL HL+1:HL HL+1:HL` = 9 41 41 35 35 35.
**Errors.** None.
**Open questions.** None.

#### ARI-16: Decimal adjust DEC(A):A (manual p. 51)
**Rule.** The assembler SHALL accept the statement `DEC(A):A`, the "decimal adjust" instruction, "the only instruction in the 8080 whose operation is affected by the auxiliary carry bit". Semantics: (1) if the low-order nibble > 9 or the auxiliary carry bit is set, increment A by 6; (2) if the high-order nibble now > 9 or FC=1, increment the high-order nibble by 6. If a carry out of the low nibble occurs in step 1 the auxiliary carry is set, otherwise reset; if a carry out of the high nibble occurs in step 2, FC is set, otherwise FC is unaffected. The auxiliary carry flag "is tested only by DEC(A):A" (p. 62). p. 64 says none of the flags are affected by "any special instructions other than DEC(A):A"; the manual does not list which flags `DEC(A):A` changes beyond FC and auxiliary carry.
**Generated code.** The instruction-set appendix (pp. 71-99) has no entry for `DEC(A):A`. The appendix on timing (p. 67) lists DEC(A):A among 4-cycle instructions.
**Acceptance criteria.**
1. WHEN `DEC(A):A` is assembled THEN the assembler SHALL accept it as a one-instruction statement (4 cycles per p. 67).
**Errors.** None.
**Open questions.** What are the object code and byte count of `DEC(A):A`? The instruction-set appendix has no entry for it.

#### ARI-17: Carry flag manipulations (manual pp. 52, 63, 94)
**Rule.** The assembler SHALL accept these carry-flag statements. `°FC:FC` and `NOT(FC):FC` are synonyms. `0:FC` is a macro combining `1:FC` and `NOT(FC):FC`. `0:FC<F>` is an inclusive OR of A with itself, "the only MOL statement using F as a 'work register'"; it "sets FZ and FP while it clears FC, FS, and auxiliary carry". The statement `FC,FC,FC,FC,FC,FC,FC,FC:A` appears in the p. 52 table with no description.
**Forms and generated code.**
```
Statements                  Expansions                  Object code
°FC:FC                     NOT(FC):FC.                    63
NOT(FC):FC                 NOT(FC):FC.                    63
1:FC                       1:FC.                          55
0:FC                       1:FC NOT(FC):FC.              55 63
0:FC<F>                    0:FC<F>.                       183
FC,FC,FC,FC,FC,FC,FC,FC:A  FC,FC,FC,FC,FC,FC,FC,FC:A.    159
```
Flag notes (p. 63): the carry flag is modified by `1:FC`, `NOT(FC):FC` (also `°FC:FC`) and the macro `0:FC`; it can be cleared by ANDing or ORing A with itself ("There is no MOL representation for the corresponding AND instruction"). "No set or clear instructions exist for the other four condition flags."
**Acceptance criteria.**
1. WHEN `°FC:FC` or `NOT(FC):FC` is assembled THEN the assembler SHALL emit 63.
2. WHEN `1:FC` is assembled THEN it SHALL emit 55.
3. WHEN `0:FC` is assembled THEN it SHALL emit `1:FC NOT(FC):FC` = 55 63.
4. WHEN `0:FC<F>` is assembled THEN it SHALL emit 183.
5. WHEN `FC,FC,FC,FC,FC,FC,FC,FC:A` is assembled THEN it SHALL emit 159.
**Errors.** None.
**Open questions.** What does `FC,FC,FC,FC,FC,FC,FC,FC:A` do? The manual gives only its object code (159, 1 byte, p. 94).

### Program flow: jumps, calls and returns

#### FLW-1: Basic unconditional transfers (manual p. 53)
**Rule.** Jump instructions transfer control to a specified label in the same module ("In MOL, the label should be in the same routine as the jump instruction"). Call instructions push the address of the next instruction and transfer control to a label; "In MOL, the label may be an external name" (written `'external-name'` in CALL). Return instructions pop an address. The 8080 has an unconditional form and eight conditional forms of each. The assembler SHALL accept:
**Forms.**
```
/label              Jump
/HL                 Indirect jump
CALL(label)         Call subroutine
CALL(n)             Restart by simulating interrupt n
RTN                 Return
```
In `CALL(label)`, label can have the form `'external-name'`. `/(STK)` is a synonym of `RTN` (p. 60).
**Generated code.** Appendix p. 82: `/s` = 195 *s (3 bytes); `/HL` = 233; `CALL(n)` = 205 n (3 bytes listed); `CALL(s)` = 205 *s; `RTN` = 201; `/(STK)` = 201.
**Acceptance criteria.**
1. WHEN `/label` is assembled THEN the assembler SHALL emit 195 followed by the two-byte address of label (the appendix writes `*s`; the appendix example `'xy':de` = 17 121 120 shows two-byte values stored low byte first).
2. WHEN `/HL` is assembled THEN it SHALL emit 233.
3. WHEN `CALL(label)` is assembled THEN it SHALL emit 205 followed by the 16-bit address of label.
4. WHEN `CALL('NAME')` uses an external name THEN the assembler SHALL emit 205 followed by a two-byte reference to NAME (compare appendix `CALL 'GNJUMP'` = 205 *'GNJUMP', p. 82).
5. WHEN `RTN` is assembled THEN it SHALL emit 201; `/(STK)` SHALL emit 201.
6. `CALL(n)` is described on p. 53 as "Restart by simulating interrupt n"; the appendix object code is unsettled, see open questions.
**Errors.** E108 ("xxx has not been defined as a label") is the only message about an undefined label; the manual does not say it applies to jumps and calls. E105 ("xxx is not a valid label") is the message for an invalid label.
**Open questions.**
- The appendix (p. 82) prints `CALL(n)` as object `205 n` but 3 bytes (a two-byte object code), 17 cycles. p. 67 lists "Call to an interrupt subroutine" as 11 cycles. What are the object code and length of `CALL(n)`, and which values of n are legal?
- A jump label "should be" in the same routine (p. 53). Is a jump to a label in a different routine an error, and which one?

#### FLW-2: Basic conditional transfers (manual pp. 53-54)
**Rule.** The assembler SHALL accept a flag test prefix `f=g?` before a jump, call or return. For the basic instructions f = FS, FZ, FP or FC, and g = 1 (flag set) or 0 (flag reset); "1 can be interpreted as 'true' and 0 as 'false'." The auxiliary carry flag cannot be tested by a conditional branch (p. 61). The 8080 has eight conditional forms of each transfer (p. 53).
**Forms.**
```
f=g? /label         Jump if flag f is in state g
f=g? CALL(label)    Call subroutine if flag f is in state g
f=g? RTN            Return if flag f is in state g
```
**Examples.**
```
FZ? CALL(STARTUP)
FSM? RTN
FC? /DIV3
```
**Generated code.** Conditional jump object codes (appendix pp. 95-96): `FZ? /s` 202 *s; `FNZ? /s` 194 *s; `FSP? /s` 242 *s; `FSM? /s` 250 *s; `FSN? /s` 250 *s (expands as FSM); `FC? /s` 218 *s; `FNC? /s` 210 *s; `FPE? /s` 234 *s; `FPO? /s` 226 *s. Timing p. 67 shows conditional call and return exist. The appendix has no entry for conditional CALL or RTN object codes.
**Acceptance criteria.**
1. WHEN `FZ? /s` is assembled THEN the assembler SHALL emit 202 *s; `FNZ? /s` 194 *s; `FSP? /s` 242 *s; `FSM? /s` 250 *s; `FC? /s` 218 *s; `FNC? /s` 210 *s; `FPE? /s` 234 *s; `FPO? /s` 226 *s.
2. WHEN `FSN? /s` is assembled THEN it SHALL be treated as `FSM? /s` = 250 *s.
3. WHEN `FZ? CALL(STARTUP)`, `FSM? RTN` or `FC? /DIV3` is assembled THEN the assembler SHALL accept it and emit the conditional call, return or jump respectively.
**Errors.** E108 is the message for an undefined label (the manual does not tie it to conditional transfers).
**Open questions.** What are the object codes of the conditional CALL and conditional RTN forms? The appendix has none, although p. 67 gives their timings.

#### FLW-3: Synonyms for flag conditions (manual p. 54)
**Rule.** The following substitutions are available for f=g, "listed in such a way that all the synonyms for a particular condition appear on the same horizontal line". "The forms in the first four columns [the two archaic and two transitional columns] should be avoided"; they remain valid synonyms. "One archaic form in particular actually means the opposite of what it says: FZ=0? means 'is the zero flag reset?' which in turn means 'is the result nonzero?'"
**Forms.**
```
Archaic forms        Transitional                Modern forms        Interpretations

FZ=1?   FZ/=0?   FZ?                             FZ?                 Zero (equal)?
FZ=0?   FZ/=1?   °FZ?   NOT(FZ)?                 FNZ?                Nonzero (unequal)?
FS=1?   FS/=0?   FS?                             FSP?                Sign positive?
FS=0?   FS/=1?   °FS?   NOT(FS)?                 FSM?    FSN?        Sign negative?
FC=1?   FC/=0?   FC?                             FC?                 Carry?
FC=0?   FC/=1?   °FC?   NOT(FC)?                 FNC?                No carry?
FP=1?   FP/=0?   FP?                             FPE?                Even parity?
FP=0?   FP/=1?   °FP?   NOT(FP)?                 FPO?                Odd parity?
```
**Acceptance criteria.**
1. WHEN any form on the FZ, FC or FP rows is used THEN the assembler SHALL treat it as identical to the modern form on that row: `FZ=1?`, `FZ/=0?`, `FZ?` -> `FZ?` (202 *s as a jump); `FZ=0?`, `FZ/=1?`, `°FZ?`, `NOT(FZ)?` -> `FNZ?` (194 *s); `FC=1?`, `FC/=0?`, `FC?` -> `FC?` (218 *s); `FC=0?`, `FC/=1?`, `°FC?`, `NOT(FC)?` -> `FNC?` (210 *s); `FP=1?`, `FP/=0?`, `FP?` -> `FPE?` (234 *s); `FP=0?`, `FP/=1?`, `°FP?`, `NOT(FP)?` -> `FPO?` (226 *s). These rows agree with the flag definitions on pp. 61-62 (FZ=1 zero, FC=1 carry, FP=1 even parity).
2. WHEN `FSP?` is used THEN it SHALL mean "sign positive" (242 *s as a jump); WHEN `FSM?` or `FSN?` is used THEN it SHALL mean "sign negative" (250 *s); `FSN?` is a synonym of `FSM?`. These agree with p. 61 (FS=0 positive, FS=1 negative), with the appendix (pp. 95-96) and with the p. 57 example `A<128?` -> `0:FC<F> FSP?`.
3. The meaning of the archaic and transitional FS forms (`FS=1?`, `FS/=0?`, `FS?`, `FS=0?`, `FS/=1?`, `°FS?`, `NOT(FS)?`) is unsettled (see open questions); the assembler SHALL NOT assign them a meaning until it is settled.
**Errors.** None stated.
**Open questions.**
- The FS rows of the p. 54 table contradict the flag appendix on p. 61. p. 54 (checked against the scan, PDF p. 58) puts `FS=1?`, `FS/=0?`, `FS?` on the line of `FSP?`, "Sign positive?", and `FS=0?`, `FS/=1?`, `°FS?`, `NOT(FS)?` on the line of `FSM?`/`FSN?`, "Sign negative?". p. 61 says FS indicates "a positive (FS=0) or a negative (FS=1) result", so by p. 61 `FS=1?` would be "sign negative" and `FS=0?` "sign positive", the reverse of p. 54. The same question covers `FS(A)=0?` and `°FS(A)?`, which p. 55 lists as valid forms. The FZ, FC and FP rows agree with p. 61. Which page is right for FS?

#### FLW-4: Conditional statements `lexp? stmt` (manual pp. 54-55)
**Rule.** The general syntax is `lexp? stmt`. lexp is a flag expression or "a logical expression in which two simple operands are compared to each other". stmt is "a single MOL statement, or a series of statements enclosed in parentheses, which is executed only if lexp is true". "The entire conditional statement must appear on one line." "The question mark, which can be read as 'implies,' binds the two elements of the conditional statement together so that they are treated as a single statement. Any blanks immediately before and after the question mark are ignored." Other statements may appear on the same line, though discouraged. When stmt is one MOL statement, the parentheses are optional; "no parentheses are needed to enclose a series of two or more instructions that are chained together, because there is no space in the chained statement."
**Forms.**
```
lexp? stmt
lexp? (stmt1 stmt2 ...)
```
**Acceptance criteria.**
1. WHEN `FZ? A+1:A` is written THEN the assembler SHALL parse `FZ?` and `A+1:A` as one conditional statement.
2. WHEN blanks surround the question mark (`FZ ? /X`) THEN the assembler SHALL ignore them.
3. WHEN stmt is a parenthesised series `(A+1:A B+1:B)` THEN all contained statements SHALL execute only if lexp is true.
4. WHEN stmt is a chained statement with no embedded blanks (e.g. `A*4+B:A`) THEN parentheses SHALL NOT be required.
5. The entire conditional statement must appear on one line (p. 54). The manual does not say what happens when it does not; see open questions.
6. WHEN other statements follow a complete conditional statement on the same line THEN the assembler SHALL accept them as separate statements, not part of the conditional (p. 54: allowed, "generally discouraged").
**Errors.** None stated.
**Open questions.**
- What does the assembler do, and with which error number, when a conditional statement does not fit on one line?
- How is `lexp? stmt` encoded when stmt is not a jump, call or return? The appendix prints object code only for `lexp? /s`. The only hint is `bc=de<A>? /s` (p. 98), whose expansion `B:A A<=>D FZ? (C:A A<=>E FZ? /s)` is encoded as `120 186 194 *end 121 187 202 *s`, a jump on the opposite flag (194 = `FNZ?`) to an unnamed point `*end` past the parenthesised part.
- For a non-jump stmt, is a conditional CALL/RTN used when stmt is `CALL(...)` or `RTN`, or a skip jump in every case?

#### FLW-5: If-then-else with two jumps (manual p. 55)
**Rule.** `lexp? /label1 /label2` is an "if-then-else" statement: "if lexp is true, go to label1; else go to label2." "The parallelism between the two jump statements makes the code fairly readable." This is the exceptional case in which a second, unconditional statement on the line is acceptable.
**Forms.**
```
lexp? /label1 /label2
```
**Acceptance criteria.**
1. WHEN `lexp? /label1 /label2` is assembled THEN the assembler SHALL generate the code for `lexp? /label1` followed by the separate unconditional statement `/label2` (195 *label2). This follows from p. 54: `/label2` is another statement on the same line, not part of the conditional.
**Errors.** None stated for this form.
**Open questions.** None. (The manual prints no expansion; the reading in criterion 1 is the p. 54 rule on extra statements.)

#### FLW-6: Testing the accumulator, `F(A)` forms (manual p. 55)
**Rule.** "All of the basic conditional instructions assume that the appropriate flag has already been set by a preceding arithmetic or logical operation." To test the accumulator when flags are not current, OR A with itself: in MOL this is `0:FC<F>` (the AND version "has no representation"). MOL provides the readable `FZ(A)?` form generating "the same code as the initial example". "All of the basic flag tests (except those that contain a C) can be modified by inserting (A) anywhere after the F." "No form that tests the carry flag can be combined with (A) because 0:FC<F> destroys FC."
**Forms.** Valid forms include:
```
FZ(A)?
F(A)NZ?
FNZ(A)?
°FS(A)?
FP(A)E?
FS(A)=0?
```
**Generated code.**
```
Examples            Expansions
F(A)Z? stmt         0:FC<F> FZ? stmt.
F(A)SP? stmt        0:FC<F> FSP? stmt.
F(A)PO? stmt        0:FC<F> FPO? stmt.
```
Appendix (p. 96): `F(A)Z? /s` 183 202 *s; `F(A)NZ? /s` 183 194 *s; `F(A)SP? /s` 183 242 *s; `F(A)SM? /s` 183 250 *s; `F(A)SN? /s` 183 250 *s; `F(A)PE? /s` 183 234 *s; `F(A)PO? /s` 183 226 *s.
**Acceptance criteria.**
1. WHEN `0:FC<F> FZ? stmt` is written THEN the assembler SHALL emit 183 then the code for `FZ? stmt`.
2. WHEN `F(A)Z? stmt` is assembled THEN it SHALL emit `0:FC<F> FZ? stmt` (183 then 202 *s for a jump).
3. WHEN `F(A)SP? /s` is assembled THEN it SHALL emit 183 242 *s; `F(A)PO? /s` SHALL emit 183 226 *s.
4. WHEN `(A)` is inserted at any position after the F in a non-carry flag test (`FZ(A)?`, `F(A)NZ?`, `FNZ(A)?`, `°FS(A)?`, `FP(A)E?`, `FS(A)=0?`) THEN the assembler SHALL accept it with the same meaning as the form without `(A)` plus a preceding `0:FC<F>`.
5. WHEN `(A)` is used in a test that contains C (carry) THEN the assembler SHALL reject it.
**Errors.** Not stated for the carry case.
**Open questions.**
- Which error number applies to a carry test with `(A)` (`FC(A)?`, `F(A)NC?`)?
- `FS(A)=0?` and `°FS(A)?` are listed as valid, but their meaning depends on the unsettled FS rows of FLW-3. Is `FS(A)=0?` sign positive (p. 61) or sign negative (p. 54 table)?

#### FLW-7: Unsigned comparisons (manual p. 56)
**Rule.** "All numbers are considered positive by MOL." A subtract or compare sets FC opposite to an add; MOL "treats comparisons as if all numbers were positive". After addition FC is set when the result is greater than 255; after subtraction or comparison FC is set if a "borrow" occurred.
**Acceptance criteria.**
1. WHEN a comparison `<`, `>=`, `>` or `<=` is assembled THEN the assembler SHALL treat both operands as unsigned (bytes 0-255, words 0-65535, p. 65). The generated code is given per form in FLW-8 to FLW-13.
**Errors.** None.
**Open questions.** None.

#### FLW-8: Basic comparison instructions A vs n, r, (HL) (manual p. 56)
**Rule.** The comparison statements compile to a compare instruction followed by a conditional transfer. The accumulator is the left operand. `n` is a number between 0 and 255; `r` is A, B, C, D, E, H, or L.
**Forms.**
```
Relational operator          Instructions                         Flags tested

Equal                    A=n?     A=r?     A=(HL)?                Z
Not equal                A/=n?    A/=r?    A/=(HL)?               Z
Less than                A<n?     A<r?     A<(HL)?                C
Greater than or equal    A>=n?    A>=r?    A>=(HL)?               C
Greater than             A>n?     A>r?     A>(HL)?                C and Z
Less than or equal       A<=n?    A<=r?    A<=(HL)?               C and Z
```
**Generated code.** The compare instruction is written `A<=>x`. The appendix has no separate entries for `A<=>x` or for `A=r?` etc.; the compare appears only inside the expansions of comparison entries (pp. 96-99), from which: `A<=>n` = 254 n; `A<=>B` = 184; `A<=>C` = 185; `A<=>D` = 186; `A<=>E` = 187; `A<=>(HL)` = 190. Flag-test jumps per FLW-2.
By analogy with the register-comparison entries (p. 98, `B:A A<=>C FZ?` etc.), the `=`, `/=`, `<`, `>=` forms would be:
```
A=r?   -> A<=>r FZ?        A/=r?  -> A<=>r FNZ?
A<r?   -> A<=>r FC?        A>=r?  -> A<=>r FNC?
```
The manual does not print these four expansions for A itself.
`>` and `<=` with a register or (HL) operand "generate more code than the others when the second operand is r or (HL) because there is no single internal flag that indicates the desired condition. Instead, both the carry flag and the zero flag must be interrogated."
**Acceptance criteria.**
1. WHEN `A=128? /s` is assembled THEN the assembler SHALL emit `A<=>128 FZ? /s` = 254 128 202 *s (appendix p. 97).
2. WHEN `A/=128? /s` is assembled THEN it SHALL emit 254 128 194 *s.
3. WHEN the compare `A<=>n` is generated THEN it SHALL be emitted as 254 n.
4. WHEN `A=r?`, `A/=r?`, `A<r?` or `A>=r?` is assembled THEN the code is unsettled (see open questions); the expected form by analogy is `A<=>r` followed by `FZ?`, `FNZ?`, `FC?`, `FNC?` respectively.
5. WHEN `A>r?`, `A<=r?`, `A>(HL)?` or `A<=(HL)?` is assembled THEN the assembler SHALL test both FC and FZ (p. 56); the exact code is unsettled (see open questions).
**Errors.** E116 ("xxxxxx is not a valid comparison. xxx has been substituted.") is the comparison error message; the manual does not list which comparisons are invalid.
**Open questions.**
- What code do `A=r?`, `A/=r?`, `A<r?`, `A>=r?` and the `(HL)` versions generate? None is printed.
- What code do `A>r?`, `A<=r?`, `A>(HL)?`, `A<=(HL)?` generate? p. 56 says both FC and FZ "must be interrogated", but no expansion is printed. This also conflicts in approach with the `<A>` register macros (FLW-10), which swap the operands and test FC only.
- What is substituted for an invalid comparison under E116?
- What does `A<=>r` encode to for r = A, H, L? Only B, C, D, E and (HL) appear in the appendix.

#### FLW-9: Comparison against a literal: increment-by-one transformation (manual pp. 56-57)
**Rule.** "Comparisons against a literal operand, n, are compiled efficiently by the trick of incrementing the literal operand by 1 when the relational operator is > or <=." The compiler performs these transformations:
```
Inefficient form            Efficient form

A>n? stmt                   A>="(n+1)"? stmt
A<=n? stmt                  A<"(n+1)"? stmt
```
**Generated code.**
```
Examples            Expansions

A=128? stmt         A<=>128 FZ? stmt.
A/=128? stmt        A<=>128 FNZ? stmt.
A<128? stmt         0:FC<F> FSP? stmt.
A>=128? stmt        0:FC<F> FSM? stmt.
A>128? stmt         A<=>129 FNC? stmt.
A<=128? stmt        A<=>129 FC? stmt.

A=256? stmt         A<=>256 FZ? stmt.
A/=256? stmt        A<=>256 FNZ? stmt.
A<256? stmt         A<=>256 FC? stmt.
A>=256? stmt        A<=>256 FNC? stmt.
A>256? stmt         A<=>257 FNC? stmt.
A<=256? stmt        A<=>257 FC? stmt.
```
Appendix object code with `/s` (p. 97):
```
A=128? /s    254 128 202 *s        A<128? /s    183 242 *s
A>128? /s    254 129 210 *s        A/=128? /s   254 128 194 *s
A<=128? /s   254 129 218 *s        A>=128? /s   183 250 *s
A=256? /s    254 256 202 *s        A<256? /s    254 256 218 *s
A>256? /s    254 257 210 *s        A/=256? /s   254 256 194 *s
A<=256? /s   254 257 218 *s        A>=256? /s   254 256 210 *s
```
**Acceptance criteria.**
1. WHEN `A=128? stmt` is assembled THEN the assembler SHALL emit `A<=>128 FZ? stmt`.
2. WHEN `A/=128? stmt` is assembled THEN it SHALL emit `A<=>128 FNZ? stmt`.
3. WHEN `A<128? stmt` is assembled THEN it SHALL emit `0:FC<F> FSP? stmt` (183 then FSP?).
4. WHEN `A>=128? stmt` is assembled THEN it SHALL emit `0:FC<F> FSM? stmt`.
5. WHEN `A>128? stmt` is assembled THEN it SHALL emit `A<=>129 FNC? stmt`.
6. WHEN `A<=128? stmt` is assembled THEN it SHALL emit `A<=>129 FC? stmt`.
7. WHEN `A=256? stmt` is assembled THEN it SHALL emit `A<=>256 FZ? stmt` (see open questions on the 256 literal).
8. WHEN `A/=256? stmt` is assembled THEN it SHALL emit `A<=>256 FNZ? stmt`; `A<256?` -> `A<=>256 FC?`; `A>=256?` -> `A<=>256 FNC?`; `A>256?` -> `A<=>257 FNC?`; `A<=256?` -> `A<=>257 FC?`.
9. WHEN `A>n?` is written with n a literal THEN the assembler SHALL compile it as `A>="(n+1)"?`, and `A<=n?` as `A<"(n+1)"?` (p. 57).
10. WHEN `A<128? /s` is assembled THEN it SHALL emit 183 242 *s; `A>=128? /s` SHALL emit 183 250 *s; `A>128? /s` 254 129 210 *s; `A<=128? /s` 254 129 218 *s (appendix p. 97).
**Errors.** E116 for an invalid comparison (see FLW-8).
**Open questions.**
- `A<128?` and `A>=128?` compile to a sign test (`0:FC<F> FSP?` / `FSM?`) instead of `A<=>128 FC?` / `FNC?`. The manual shows this only for 128 and gives no rule. Is 128 the only literal treated this way?
- The 256 examples and appendix entries compile `A<=>256` and `A<=>257`, printed as `254 256` and `254 257` with 5 bytes in total, so the operand is one byte. 256 and 257 do not fit in a byte, and p. 56 says n is "a number between 0 and 255". What does the assembler emit (or report) for a literal above 255, including `A>255?`, which the +1 rule turns into `A>=256?`?

#### FLW-10: Comparisons between registers, byte size (manual p. 57)
**Rule.** "MOL macros allow comparisons between any two registers as long as they are of the same size. These macros require <A> to be specified as a work register." The compiler may choose which register goes in the accumulator, so every relational operator generates the same amount of code. r is A, B, C, D, E, H, L or (HL).
**Forms.**
```
r1=r2<A>?          r1/=r2<A>?
r1<r2<A>?          r1>=r2<A>?
r1>r2<A>?          r1<=r2<A>?
```
**Generated code.**
```
Examples                Expansions

B=C<A>? stmt            B:A A<=>C FZ? stmt.
B<C<A>? stmt            B:A A<=>C FC? stmt.
B>C<A>? stmt            C:A A<=>B FC? stmt.

(HL)=C<A>? stmt         (HL):A A<=>C FZ? stmt.
(HL)<C<A>? stmt         (HL):A A<=>C FC? stmt.
(HL)>C<A>? stmt         C:A A<=>(HL) FC? stmt.
```
Appendix object code with `/s` (pp. 98-99):
```
b=c<A>? /s     120 185 202 *s       b<c<A>? /s    120 185 218 *s
b>c<A>? /s     121 184 218 *s       b/=c<A>? /s   120 185 194 *s
b<=c<A>? /s    121 184 210 *s       b>=c<A>? /s   120 185 210 *s
(HL)=c<A>? /s  126 185 202 *s       (HL)<c<A>? /s 126 185 218 *s
(HL)>c<A>? /s  121 190 218 *s       (HL)/=c<A>? /s 126 185 194 *s
(HL)<=c<A>? /s 121 190 210 *s       (HL)>=c<A>? /s 126 185 210 *s
b=(HL)<A>? /s  120 190 202 *s       b<(HL)<A>? /s 120 190 218 *s
b>(HL)<A>? /s  126 184 218 *s       b/=(HL)<A>? /s 120 190 194 *s
b<=(HL)<A>? /s 126 184 210 *s       b>=(HL)<A>? /s 120 190 210 *s
```
Rule of operand order (from the examples and appendix): `r1=r2`, `r1/=r2`, `r1<r2`, `r1>=r2` load r1 into A and compare with r2; `r1>r2` and `r1<=r2` load r2 into A and compare with r1, using FC? for `>` and FNC? for `<=`.
**Acceptance criteria.**
1. WHEN `B=C<A>? stmt` is assembled THEN the assembler SHALL emit `B:A A<=>C FZ? stmt`.
2. WHEN `B<C<A>? stmt` is assembled THEN it SHALL emit `B:A A<=>C FC? stmt`.
3. WHEN `B>C<A>? stmt` is assembled THEN it SHALL emit `C:A A<=>B FC? stmt` (121 184 218 *s for the `/s` form).
4. WHEN `B/=C<A>? /s` is assembled THEN it SHALL emit 120 185 194 *s.
5. WHEN `B<=C<A>? /s` is assembled THEN it SHALL emit `C:A A<=>B FNC? /s` = 121 184 210 *s.
6. WHEN `B>=C<A>? /s` is assembled THEN it SHALL emit `B:A A<=>C FNC? /s` = 120 185 210 *s.
7. WHEN `(HL)=C<A>? stmt` is assembled THEN it SHALL emit `(HL):A A<=>C FZ? stmt`; `(HL)<C<A>? stmt` -> `(HL):A A<=>C FC? stmt`; `(HL)>C<A>? stmt` -> `C:A A<=>(HL) FC? stmt`.
8. WHEN `B=(HL)<A>? /s` is assembled THEN it SHALL emit `B:A A<=>(HL) FZ? /s` = 120 190 202 *s; `B>(HL)<A>? /s` -> 126 184 218 *s; `B<=(HL)<A>? /s` -> 126 184 210 *s.
9. These macros "require <A> to be specified as a work register" (p. 57). The manual does not say what happens when `<A>` is omitted; see open questions.
**Errors.** None stated. E116 is the generic comparison message.
**Open questions.**
- What happens, and with which error, when `<A>` is omitted from a register-to-register comparison (e.g. `B=C?`)?
- r may be A (p. 57). What does `A=B<A>?` generate, and how does it differ from `A=B?` (FLW-8)?
- Is `(HL)=(HL)<A>?` allowed?
- p. 56 says `>` and `<=` against a register need both FC and FZ, but these macros swap the operands and test FC only (`B>C<A>?` -> `C:A A<=>B FC?`). Both are printed. Which approach applies to `A>r?` (FLW-8)?

#### FLW-11: Comparisons between register pairs (manual p. 57)
**Rule.** The same macros apply to register pairs of the same size. Each rr is BC, DE, or HL; `<A>` is required.
**Forms.**
```
rr1=rr2<A>?
rr1/=rr2<A>?
rr1<rr2<A>?
rr1>=rr2<A>?
rr1>rr2<A>?
rr1<=rr2<A>?
```
**Generated code.**
```
Examples                Expansions

BC=DE<A>? stmt          B:A A<=>D FZ? (C:A A<=>E FZ? stmt).
BC<DE<A>? stmt          C:A A-E:A B:A A-FC-D:A FC? stmt.
BC>DE<A>? stmt          E:A A-C:A D:A A-FC-B:A FC? stmt.
```
Appendix object code with `/s` (p. 98):
```
bc=de<A>? /s      120 186 194 *end 121 187 202 *s      (B:A A<=>D FZ? (C:A A<=>E FZ? /s))
bc<de<A>? /s      121 147 120 154 218 *s              (C:A A-E:A B:A A-FC-D:A FC? /s)
bc>de<A>? /s      123 145 122 152 218 *s              (E:A A-C:A D:A A-FC-B:A FC? /s)
bc/=de<A>? /s     120 186 194 *s 121 187 194 *s       (B:A A<=>D FNZ? /s C:A A<=>E FNZ? /s)
bc<=de<A>? /s     123 145 122 152 210 *s              (E:A A-C:A D:A A-FC-B:A FNC? /s)
bc>=de<A>? /s     121 147 120 154 210 *s              (C:A A-E:A B:A A-FC-D:A FNC? /s)
```
**Acceptance criteria.**
1. WHEN `BC=DE<A>? stmt` is assembled THEN the assembler SHALL emit `B:A A<=>D FZ? (C:A A<=>E FZ? stmt)`.
2. WHEN `BC<DE<A>? stmt` is assembled THEN it SHALL emit `C:A A-E:A B:A A-FC-D:A FC? stmt`.
3. WHEN `BC>DE<A>? stmt` is assembled THEN it SHALL emit `E:A A-C:A D:A A-FC-B:A FC? stmt`.
4. WHEN `BC/=DE<A>? /s` is assembled THEN it SHALL emit `B:A A<=>D FNZ? /s C:A A<=>E FNZ? /s` = 120 186 194 *s 121 187 194 *s.
5. WHEN `BC<=DE<A>? /s` is assembled THEN it SHALL emit 123 145 122 152 210 *s; `BC>=DE<A>? /s` SHALL emit 121 147 120 154 210 *s.
**Errors.** E116 for an invalid comparison.
**Open questions.**
- The appendix encodes the nested `FZ? (C:A A<=>E FZ? /s)` of `bc=de<A>? /s` as `194 *end` (jump if not zero) to an address `*end`, followed by `121 187 202 *s`. `*end` is not defined anywhere; by the byte count (10) it is the address after the final jump. Is `*end` the address of the first byte after the statement's code?
- `BC/=DE<A>? /s` is printed only with a jump (`... FNZ? /s C:A A<=>E FNZ? /s`), which jumps to s from two places. What does `BC/=DE<A>? stmt` generate when stmt is not a jump?
- What happens when rr1 and rr2 are the same pair?
- The appendix prototypes are `bc` and `de` (p. 98); the p. 71 legend defines only `b` (B to L) and `bc` (BC, DE or HL). Does `de` stand for any pair other than the first, so that `DE/=HL<A>?` (used on p. 60) follows the same pattern?

#### FLW-12: Comparisons to zero, A (manual p. 58)
**Rule.** "In MOL/8080, with its bias toward unsigned numbers, the only test against zero that makes sense is a test for equality (or inequality)." Nonetheless: `A<0?` is always false; `A>=0?` is always true; `A>0?` is the same as `A/=0?`; `A<=0` "could have been the same as A=0? but the compiler generates a less efficient A<1? test." "These tests are obviously to be avoided."
**Generated code.**
```
Examples            Expansions
A=0? stmt           0:FC<F> FZ? stmt.
A/=0? stmt          0:FC<F> FNZ? stmt.
A<0? stmt           A<=>0 FC? stmt.
A>=0? stmt          A<=>0 FNC? stmt.
A>0? stmt           0:FC<F> FNZ? stmt.
A<=0? stmt          A<=>1 FC? stmt.
```
Appendix (pp. 96-97): `A=0? /s` 183 202 *s; `A<0? /s` 254 0 218 *s; `A>0? /s` 183 194 *s; `A/=0? /s` 183 194 *s; `A<=0? /s` 254 1 218 *s; `A>=0? /s` 254 0 210 *s.
**Acceptance criteria.**
1. WHEN `A=0? stmt` is assembled THEN the assembler SHALL emit `0:FC<F> FZ? stmt`.
2. WHEN `A/=0? stmt` is assembled THEN it SHALL emit `0:FC<F> FNZ? stmt`.
3. WHEN `A<0? stmt` is assembled THEN it SHALL emit `A<=>0 FC? stmt` (254 0 218 *s as a jump).
4. WHEN `A>=0? stmt` is assembled THEN it SHALL emit `A<=>0 FNC? stmt` (254 0 210 *s).
5. WHEN `A>0? stmt` is assembled THEN it SHALL emit `0:FC<F> FNZ? stmt` (183 194 *s).
6. WHEN `A<=0? stmt` is assembled THEN it SHALL emit `A<=>1 FC? stmt` (254 1 218 *s).
**Errors.** None.
**Open questions.** None. (The manual specifies no warning for these tests; it only says they "are obviously to be avoided".)

#### FLW-13: Comparisons of registers and register pairs to zero (manual p. 58)
**Rule.** "Any of the general registers or register pairs can be tested for equality or inequality to zero. Again, <A> must be specified as a work register." The form list shows `<A>` on both the byte and the pair forms, but the byte examples (`B/=0?`, `(HL)=0?`) and the appendix byte entries (`b=0? /s`, `(HL)=0? /s`) have no `<A>`. The printed byte expansions increment then decrement the register; the pair expansion inclusive-ORs the two bytes in A.
**Forms.**
```
r1=0<A>?           rr1=0<A>?
r1/=0<A>?          rr1/=0<A>?
```
(Each r is A, B, C, D, E, H, L, or (HL). Each rr is BC, DE, or HL.)
**Generated code.**
```
Examples            Expansions
B/=0? stmt          B+1:B B-1:B FNZ? stmt.
(HL)=0? stmt        (HL)+1:(HL) (HL)-1:(HL) FZ? stmt.
BC=0<A>? stmt       B:A A+*C:A FZ? stmt.
```
Appendix (pp. 97-98): `b=0? /s` 4 5 202 *s; `b/=0? /s` 4 5 194 *s; `(HL)=0? /s` 52 53 202 *s; `(HL)/=0? /s` 52 53 194 *s; `bc=0<A>? /s` 120 177 202 *s; `bc/=0<A>? /s` 120 177 194 *s.
**Acceptance criteria.**
1. WHEN `B/=0? stmt` is assembled THEN the assembler SHALL emit `B+1:B B-1:B FNZ? stmt` (4 5 194 *s as a jump).
2. WHEN `(HL)=0? stmt` is assembled THEN it SHALL emit `(HL)+1:(HL) (HL)-1:(HL) FZ? stmt` (52 53 202 *s).
3. WHEN `BC=0<A>? stmt` is assembled THEN it SHALL emit `B:A A+*C:A FZ? stmt` (120 177 202 *s).
4. WHEN `BC/=0<A>? /s` is assembled THEN it SHALL emit 120 177 194 *s.
5. WHEN `B=0? /s` is assembled THEN it SHALL emit 4 5 202 *s; `(HL)/=0? /s` SHALL emit 52 53 194 *s (appendix pp. 97-98).
**Errors.** None stated.
**Open questions.**
- For byte registers, is the form `r=0<A>?` (form list), `r=0?` (examples and appendix), or both? If `B=0<A>?` is accepted, what does it generate?
- Is `BC=0?` without `<A>` accepted? The text says `<A>` "must be specified".
- For r = A, does `A=0<A>?` generate the FLW-12 code (`0:FC<F> FZ?`)?

#### FLW-14: Increment/decrement followed by a zero test: loop-end optimization (manual pp. 58-59, 86-89)
**Rule.** "The MOL compiler treats such a combination as a compound statement" and transforms the statement pairs below into the efficient forms. "Thus the programmer is free to use either form with the knowledge that the same code is generated for both. The first form is generally preferred for its readability." r is A, B, C, D, E, H, L or (HL), the same register in both statements.
**Forms.**
```
Inefficient form            Efficient form

r+1:r r=0? stmt            r+1:r FZ? stmt
r+1:r r/=0? stmt           r+1:r FNZ? stmt
r-1:r r=0? stmt            r-1:r FZ? stmt
r-1:r r/=0? stmt           r-1:r FNZ? stmt
```
**Example.**
```
B-1:B B/=0? /LOOP;
```
is compiled as
```
B-1:B FNZ? /LOOP;
```
**Generated code (appendix pp. 86-89).**
```
A+1:A A=0? /loop     60 202 *loop        A+1:A A/=0? /loop    60 194 *loop
b+1:b b=0? /loop     4 202 *loop         b+1:b b/=0? /loop    4 194 *loop
A-1:A A=0? /loop     61 202 *loop        A-1:A A/=0? /loop    61 194 *loop
b-1:b b=0? /loop     5 202 *loop         b-1:b b/=0? /loop    5 194 *loop
```
The manual's earlier loop example (p. 37) `ZFILL  A:(HL) HL+1:HL C-1:C C/=0? /ZFILL;` contains the same pattern.
**Acceptance criteria.**
1. WHEN `B-1:B B/=0? /LOOP` is assembled THEN the assembler SHALL emit the same bytes as `B-1:B FNZ? /LOOP` = 5 194 *LOOP.
2. WHEN `A+1:A A=0? /loop` is assembled THEN it SHALL emit 60 202 *loop (no `0:FC<F>`).
3. WHEN `b+1:b b/=0? /loop` is assembled THEN it SHALL emit 4 194 *loop.
4. WHEN `r-1:r r=0? stmt` is assembled THEN it SHALL emit `r-1:r FZ? stmt` with no re-test of r.
5. WHEN the register tested differs from the register incremented/decremented (`B-1:B C/=0?`) THEN the pair is not one of the listed combinations, and `C/=0?` SHALL be compiled as in FLW-13.
**Errors.** None.
**Open questions.**
- Both statements must be on the same line, because "only the statements on the current line are available for analysis" (p. 56, FLW-19). Must they also be adjacent, with no other statement between them? The manual says only "such a combination".
- What does `(HL)+1:(HL) (HL)=0? stmt` generate? p. 59 allows r = (HL), but the appendix has no (HL) entry.

#### FLW-15: Compound conditional statements (manual p. 59)
**Rule.** "A compound conditional statement" ANDs two or more logical expressions: `lexp1? lexp2? stmt` means "if lexp1 and lexp2 are both true, execute stmt." It is equivalent to `lexp1? (lexp2? stmt)`; "if parentheses can be avoided, the code is more readable."
**Forms.**
```
lexp1? lexp2? stmt
lexp1? (lexp2? stmt)
```
**Example.**
```
A>='a'? A<='z'? A-"('a'-'A')":A
```
(Converts lower-case to upper-case: "If A is greater than or equal to 'a', then if A is less than or equal to 'z', then ... subtract the difference between the two cases." Implicit assumptions: character codes between 'a' and 'z' are lower-case; upper-case letters parallel the lower-case letters.)
**Acceptance criteria.**
1. WHEN `lexp1? lexp2? stmt` is assembled THEN the assembler SHALL generate the same code as `lexp1? (lexp2? stmt)`.
2. WHEN `A>='a'? A<='z'? A-"('a'-'A')":A` is assembled THEN the assembler SHALL generate the test for `A>='a'`, then the test for `A<='z'` (compiled as `A<"('z'+1)"?` by FLW-9), then `A-n:A` with n = 'a'-'A', the subtraction executed only if both tests are true.
3. WHEN more than two logical expressions are chained `lexp1? lexp2? lexp3? stmt` THEN all SHALL be ANDed.
**Errors.** None stated.
**Open questions.** How is the nesting encoded (which jump skips what)? The manual prints no expansion or object code for a compound conditional; see FLW-4.

#### FLW-16: Inclusive OR of conditions by negation (manual pp. 59-60)
**Rule.** An inclusive OR of logical expressions is expressed by negating each expression (nexp) and jumping past stmt. To execute stmt if either lexp1 or lexp2 is true:
```
          nexp1? nexp2? /label
                stmt;
label     ;
```
"Naturally, no parentheses are needed around stmt, even if it's a series of statements, when it appears on a line of its own."
**Example.** Call an initialization routine if either the accumulator's sign bit is set or DE = HL:
```
lexp1 is FSM(A)         lexp2 is DE=HL<A>
nexp1 is FSP(A)         nexp2 is DE/=HL<A>
```
```
          FSP(A)? DE/=HL<A>? /NEXT;
          CALL(INITIALIZE);
NEXT      ;
```
**Acceptance criteria.**
1. WHEN `FSP(A)? DE/=HL<A>? /NEXT;` is assembled THEN the assembler SHALL accept it as the compound conditional `FSP(A)? (DE/=HL<A>? /NEXT)` (FLW-15), with `FSP(A)?` as in FLW-6 (`0:FC<F> FSP?`) and `DE/=HL<A>?` as in FLW-11. The manual prints no code for this example.
2. WHEN `CALL(INITIALIZE);` is on the next line and `NEXT` labels an empty statement on the line after THEN `NEXT` SHALL be the address after the CALL (`CALL(s)` is 3 bytes, p. 82).
3. WHEN stmt stands on a line of its own THEN parentheses around it SHALL NOT be required, even for a series of statements (p. 60).
**Errors.** None stated.
**Open questions.** None beyond FLW-4 (encoding of a conditional whose stmt is not a jump) and FLW-11 (`DE/=HL<A>?`).

#### FLW-17: Indirect jump macros (manual pp. 60, 82)
**Rule.** "The following macros provide additional unconditional jumps. The basic instructions /HL and /(STK) are included here for completeness." `/rr` with rr = BC, DE or HL jumps to the address in rr. `/BC` and `/DE` push the pair and return. `/(STK)` is a synonym for `RTN`.
**Forms.**
```
/rr    (rr is BC, DE, or HL)

Statements          Expansions
/BC                 BC:STK RTN.
/DE                 DE:STK RTN.
/HL                 /HL.
/(STK)              RTN.
```
**Generated code.** Appendix: `/BC` 197 201; `/DE` 213 201; `/HL` 233; `/(STK)` 201.
**Acceptance criteria.**
1. WHEN `/BC` is assembled THEN the assembler SHALL emit `BC:STK RTN` = 197 201.
2. WHEN `/DE` is assembled THEN it SHALL emit 213 201.
3. WHEN `/HL` is assembled THEN it SHALL emit 233.
4. WHEN `/(STK)` is assembled THEN it SHALL emit 201.
**Errors.** None stated.
**Open questions.** None.

#### FLW-18: Indexed jump (manual pp. 60, 69, 82)
**Rule.** The indexed jump `/label0-labeln(A)` (n between 1 and 255) is "the most powerful control structure available in MOL/8080. It corresponds to the 'computed go to' of FORTRAN. In MOL, the A register always contains the index into the jump table. Execution falls through to the next statement if the number in A is not in the range from 0 to n." The programmer may treat that condition as an error or ignore it. The E112 action text (p. 69) gives the label rules: "in each label, all the letters appear before all the digits. Make sure the alphabetic parts of the two labels match. Make sure that the numeric part of the first label is 0." The p. 60 example's expansion lists every label from TAG0 to TAG3, so the table holds the labels whose numeric parts run from 0 to n.
**Forms.**
```
/label0-labeln(A)      (n is between 1 and 255)
```
**Generated code.**
```
Example             Expansion
/TAG0-TAG3(A)       CALL('GN JUMP')
                     B(4)
                     P(TAG0,TAG1,TAG2,TAG3).
```
Appendix (p. 82): `/s0-sn(A)`, expansion `CALL 'GNJUMP' B(n) *s0 *s1 *s2 *s3 ... *sn`, object code `205 *'GNJUMP' n *s0 *s1 *s2 *s3 ...` (cut off, no closing bracket), 14 bytes, cycles `?`.
**Acceptance criteria.**
1. WHEN `/TAG0-TAG3(A)` is assembled THEN the assembler SHALL emit `CALL('GN JUMP') B(4) P(TAG0,TAG1,TAG2,TAG3)`: 205 and the two-byte address of the library routine, one byte with the value 4, then the two-byte addresses of TAG0, TAG1, TAG2, TAG3 (see open questions on the routine name).
2. WHEN the labels break a rule in the E112 action text (letters after digits, different alphabetic parts, first numeric part not 0) THEN the assembler SHALL report E112 ("The indexed branch xxx is invalid. The statement has been ignored.") and generate no code for the statement.
**Errors.** E112 as above.
**Open questions.**
- Is the routine name `'GN JUMP'` (p. 60, with a blank) or `'GNJUMP'` (p. 82)?
- What does the count byte hold? p. 60 prints `B(4)` for 4 labels (n = 3); the appendix prints `B(n)` and object `n` for labels s0 to sn (n+1 labels).
- The appendix byte count 14 fits 3 + 1 + 5 x 2, i.e. five labels, which no printed form explains. What is it for?
- What happens, and with which error, when n is outside 1-255?

#### FLW-19: Code generation sees only the current line (manual p. 56)
**Rule.** MOL is "a language ... in which only the statements on the current line are available for analysis". For that reason MOL treats comparisons as unsigned and does not choose a flag test from an arithmetic statement on an earlier line.
**Acceptance criteria.**
1. WHEN the assembler generates code for a comparison or a compound statement (FLW-7 to FLW-15) THEN it SHALL use only the statements on the current source line.
2. WHEN `B-1:B` and `B/=0? /LOOP` are on different lines THEN the FLW-14 transformation SHALL NOT apply, and `B/=0?` SHALL be compiled as in FLW-13 (`B+1:B B-1:B FNZ?`).
**Errors.** None.
**Open questions.** None.

### Interrupt handling

#### INT-1: Input and output instructions (manual pp. 61, 95)
**Rule.** The 8080 can handle up to 256 input devices and 256 output devices; each device sends and receives its data through the accumulator 8 bits at a time. A device is assigned a port with a hardware-assigned address from 0 to 255. The assembler SHALL accept:
**Forms.**
```
A:PORT(n)          Send the contents of the accumulator to device n
PORT(n):A          Read 8 bits from device n into the accumulator
```
**Generated code.** Appendix p. 95: `A:PORT(n)` = 211 n; `PORT(n):A` = 219 n (2 bytes each, 10 cycles).
**Acceptance criteria.**
1. WHEN `A:PORT(n)` is assembled with n in 0-255 THEN the assembler SHALL emit 211 n.
2. WHEN `PORT(n):A` is assembled with n in 0-255 THEN the assembler SHALL emit 219 n.
**Errors.** None stated.
**Open questions.** What happens, and with which error, when the port number is outside 0-255?

#### INT-2: Enabling and disabling interrupts (manual pp. 61, 95)
**Rule.** `1:FI` enables interrupts; `0:FI` disables interrupts. "Interrupts have no priorities except as they are assigned by the software."
**Forms.**
```
1:FI               Enable interrupts
0:FI               Disable interrupts
```
**Generated code.** Appendix: `1:FI` = 251; `0:FI` = 243.
**Acceptance criteria.**
1. WHEN `1:FI` is assembled THEN the assembler SHALL emit 251.
2. WHEN `0:FI` is assembled THEN the assembler SHALL emit 243.
**Errors.** None.
**Open questions.** None.

#### INT-3: WAIT (manual pp. 61, 95)
**Rule.** `WAIT` halts execution until an interrupt occurs.
**Generated code.** Appendix p. 95: `WAIT` = 118 (1 byte, 4 cycles).
**Acceptance criteria.**
1. WHEN `WAIT` is assembled THEN the assembler SHALL emit 118.
**Errors.** None.
**Open questions.** If a listing shows cycle counts, which figure applies to `WAIT`? The appendix (p. 95) prints 4; the timing table (p. 67) gives 7 for "Wait for interrupt (when the interrupt is already present)".

#### INT-4: PAUSE (manual pp. 61, 95)
**Rule.** `PAUSE` delays for 4 cycles; `PAUSE(n)` delays for 4*n cycles. `PAUSE` is a no-operation instruction (p. 67: "PAUSE (no operation)"). The appendix expands `PAUSE(2)` and `PAUSE(3)` to 2 and 3 `PAUSE` statements, which implies n of them for `PAUSE(n)`. Also, "Any error occurring in the main location causes three PAUSE statements (three zero bytes) to be inserted in the object stream" (error appendix, p. 68).
**Forms.**
```
PAUSE               Delay for 4 cycles
PAUSE(n)            Delay for 4*n cycles
```
**Generated code.** Appendix: `PAUSE` = 0; `PAUSE(2)` = 0 0; `PAUSE(3)` = 0 0 0.
**Acceptance criteria.**
1. WHEN `PAUSE` is assembled THEN the assembler SHALL emit 0.
2. WHEN `PAUSE(2)` is assembled THEN it SHALL emit `PAUSE PAUSE` = 0 0.
3. WHEN `PAUSE(3)` is assembled THEN it SHALL emit 0 0 0.
4. WHEN `PAUSE(n)` is assembled THEN it SHALL emit n zero bytes.
**Errors.** None stated for n = 0 or very large n.
**Open questions.** What is the valid range of n in `PAUSE(n)` (in particular 0, 1, and the upper limit)?

#### INT-5: Returns from interrupt handlers and restart calls (manual pp. 53, 61)
**Rule.** "Return instructions, used within called subroutines and interrupt handlers, pop an address off of the stack and use it to return to the caller or to the interrupted routine." There is no separate return-from-interrupt statement in these chapters: `RTN` is used (FLW-1). The restart instruction "performs a direct call to an interrupt handler identified by its interrupt slot number", and is written `CALL(n)` (FLW-1). Interrupt enabling/disabling and WAIT are INT-2 and INT-3.
**Acceptance criteria.**
1. WHEN `RTN` appears in an interrupt handler THEN the assembler SHALL emit 201 (same as any return).
**Errors.** None.
**Open questions.** None beyond FLW-1 (encoding and range of `CALL(n)`).

### Notes on: condition flags, arithmetic, timing, errors, character set (manual pp. 61-71, 100)


Sources: manual pages 61-71 and 100 (PDF pages 65-75 and 104). Notation: `°` is the NOT sign, `*` is the asterisk, MOL statements contain no blanks. Page numbers are manual pages.

### Appendix: Condition flags (manual pp. 61-64)

#### FLG-1: The five condition flags and the flag byte (manual pp. 61-62)

**Rule.** The 8080 has five condition flags: S (FS), Z (FZ), A (auxiliary carry; the manual gives it no "FA"-style name), P (FP), C (FC). All except the auxiliary carry may be tested by the conditional branch instructions. Whenever the accumulator is saved on a stack, the flags are stored in an accompanying "flag byte" with this layout (bit 7 to bit 0):

```
 7   6   5   4   3   2   1   0
| S | Z | . | A | . | P | . | C |
```

The periods are undefined bits. Meaning of the flags:
- FS: FS=0 if the previous arithmetic or logical operation produced a positive result, FS=1 if negative.
- FZ: FZ=1 if the previous arithmetic or logical operation produced a zero result, FZ=0 if nonzero. The manual notes that this is exactly opposite to what one would expect.
- A (auxiliary carry): a carry across the middle of the accumulator (out of the right hexadecimal digit into the left one). It is tested only by DEC(A):A (decimal adjust). The manual says it is not used in any existing MOL/8080 programs.
- FP: FP=1 if the result of the previous logical or arithmetic operation has an even number of one bits, FP=0 if odd, not counting the carry bit.
- FC: FC=1 if the previous addition (or subtraction) caused a carry (or borrow) out of the high-order bit of the result. If not, or if a logical operation (including 0:A) occurred more recently, FC=0.

Boxed note: the flags FS, FZ, A and FP are not affected by any operation on register pairs. Boxed note: FC is not affected by instructions that increment or decrement a register pair, but it is affected by the addition of two register pairs.

**Acceptance criteria.**
1. The flags FS, FZ, FP and FC SHALL be testable by the conditional branch instructions (the manual states that all flags but the auxiliary carry may be tested; the syntax is in the program-flow chapter).
2. WHEN the accumulator is saved on a stack THEN the flags SHALL be stored in an accompanying flag byte with the bit layout above (S bit 7, Z bit 6, A bit 4, P bit 2, C bit 0; bits 5, 3 and 1 undefined).
3. WHEN a statement operates on register pairs, other than the addition of two register pairs, THEN FS, FZ, A and FP SHALL be unchanged by it, and FC SHALL be unchanged by an increment or decrement of a register pair.
4. WHEN two register pairs are added THEN FC SHALL be affected (see also FLG-4).

**Open questions.**
1. The manual says the auxiliary carry "may not be tested by the conditional branch instructions" and that only DEC(A):A tests it. It gives no MOL name or test for it. Does the assembler reject a statement that tries to test the auxiliary carry, and with which error number? (The manual does not say.)
2. Is the auxiliary carry's "not used in any existing MOL/8080 programs" a restriction or only an observation? (The manual does not say.)

#### FLG-2: Carry flag behaviour and its setting rules (manual pp. 62-63)

**Rule.** Logical operations always clear FC. Shift instructions always copy a bit from the A register into FC. FC is set to 1 in exactly these shift cases, and in all other cases a shift instruction sets FC to 0:

```
                 | Left shift              | Right shift
 9-bit shift     | If the bit discarded by the shift is a one-bit (both directions)
 8-bit shift     | If result is odd.       | If result is negative.
```

**Acceptance criteria.**
1. WHEN a shift instruction executes THEN it SHALL copy a bit from the A register into FC.
2. WHEN a 9-bit shift (left or right) discards a one-bit THEN FC SHALL be 1, otherwise 0.
3. WHEN an 8-bit left shift's result is odd THEN FC SHALL be 1, otherwise 0.
4. WHEN an 8-bit right shift's result is negative THEN FC SHALL be 1, otherwise 0.
5. WHEN a logical operation other than a shift (including 0:A) executes THEN FC SHALL be 0 afterwards.

**Open questions.**
1. The manual does not define "9-bit shift" and "8-bit shift" in terms of MOL statements (see the logical-operations chapter, p. 42 ff.). Are shifts "logical operations" for the rule that logical operations always clear FC? The manual treats them separately here (shifts set FC from the table), so criterion 5 is read as applying to logical operations other than shifts.

#### FLG-3: Modifying the carry flag; 0:FC<F> (manual p. 63)

**Rule.** The carry flag can be modified by the machine instructions `1:FC` and `NOT(FC):FC` (also coded `°FC:FC`), and by the macro instruction `0:FC`, which is a combination of the other two. FC can also be cleared by ANDing or inclusive ORing the A register against itself, incidentally modifying the other flags. In MOL the required inclusive OR instruction is represented by `0:FC<F>`, which is the only MOL statement using F as a "work register". There is no MOL representation for the corresponding AND instruction. `0:FC<F>` sets FZ and FP while it clears FC, FS and the auxiliary carry. No set or clear instructions exist for the other four condition flags.

**Forms.**
```
1:FC
NOT(FC):FC
°FC:FC
0:FC
0:FC<F>
```

**Acceptance criteria.**
1. WHEN `1:FC` is compiled THEN the assembler SHALL generate the machine instruction that sets FC.
2. WHEN `NOT(FC):FC` or `°FC:FC` is compiled THEN the assembler SHALL generate the same code for both (complement carry).
3. WHEN `0:FC` is compiled THEN the assembler SHALL generate the combination of the other two instructions, `1:FC` and `NOT(FC):FC`.
4. WHEN `0:FC<F>` is compiled THEN the assembler SHALL generate the inclusive OR instruction that ORs the A register with itself (F is used as a "work register"). After it executes, FZ and FP are set and FC, FS and the auxiliary carry are cleared.
5. The manual says that no set or clear instructions exist for FS, FZ, FP and the auxiliary carry. It says nothing about what the assembler does with a statement that tries (see open question 2).

**Open questions.**
1. The manual does not give the object bytes or the order of the two instructions in `0:FC` on these pages (see the instruction-set appendix, pp. 72-99).
2. What does the assembler do, and which error message does it issue, for a statement that tries to set or clear FS, FZ, FP or the auxiliary carry? (The manual says only that no such instruction exists.)
3. There is no MOL representation for the AND form that also clears FC. Does the assembler reject an attempt to write one? (The manual does not say.)

#### FLG-4: Flag effects of arithmetic instructions (manual p. 63)

**Rule.** Summary by instruction type, arithmetic:
- Single-precision increment and decrement instructions affect all the flags except FC.
- Double-precision increment and decrement instructions affect no flags.
- The four instructions that add a register pair to HL affect only FC.
- All arithmetic instructions (except for increments, decrements and double-precision adds) affect all five flags.

**Acceptance criteria.**
1. WHEN a single-precision increment or decrement executes THEN it SHALL affect all flags except FC.
2. WHEN a double-precision increment or decrement executes THEN it SHALL affect no flags.
3. WHEN one of the four instructions that add a register pair to HL executes THEN it SHALL affect only FC.
4. WHEN any other arithmetic instruction executes (not an increment, decrement or double-precision add) THEN it SHALL affect all five flags.

**Open questions.**
1. Which four instructions add a register pair to HL is not stated on this page. (The timing table on p. 67 mentions adding "a register pair or SP"; the list is in the arithmetic chapter, p. 46 ff.)
2. Does "double-precision increment and decrement" include SP? (p. 67 lists "register, register pair, or SP" together; this page does not say.)

#### FLG-5: Flag effects of logical instructions (manual p. 63)

**Rule.** Shifts affect only FC (see FLG-2). `NOT(A):A` is a special instruction that affects no flags. All other logical instructions affect all the flags, but FC and the auxiliary carry provide little information: FC is always cleared, while auxiliary carry is set by ANDs and cleared by both ORs. Example from the manual: `0:A` (an exclusive OR instruction) sets FZ and FP while clearing the other three flags.

**Acceptance criteria.**
1. WHEN `NOT(A):A` executes THEN it SHALL affect no flags.
2. WHEN `0:A` executes (it is an exclusive OR instruction) THEN FZ and FP SHALL be set and the other three flags (FS, FC, auxiliary carry) cleared.
3. WHEN a shift executes THEN it SHALL affect only FC.
4. WHEN a logical instruction other than a shift or `NOT(A):A` executes THEN it SHALL affect all the flags, FC SHALL be cleared, and the auxiliary carry SHALL be set by ANDs and cleared by both ORs.

**Open questions.**
1. The manual says "both ORs" without naming them. Are they the inclusive OR and the exclusive OR? (The `0:A` example, an exclusive OR that clears the auxiliary carry, and the inclusive OR in `0:FC<F>` on the same page suggest so.)

#### FLG-6: Flag effects of other instructions (manual p. 64)

**Rule.** None of the flags are affected by loads, stores, stack operations (except for `STK:A`), register transfers and exchanges, or any special instructions other than `DEC(A):A`.

**Acceptance criteria.**
1. WHEN a load, store, stack operation other than `STK:A`, register transfer or exchange executes THEN it SHALL affect none of the flags.
2. WHEN a special instruction other than `DEC(A):A` executes THEN it SHALL affect none of the flags.

**Open questions.**
1. What does `STK:A` do to the flags? The manual excepts it from the rule above without saying. (p. 61 says the flags are stored in a flag byte whenever the accumulator is saved on a stack; restoring them on `STK:A` is not stated.)
2. What flags does `DEC(A):A` affect? The manual excepts it from the rule above and says only that it tests the auxiliary carry (p. 62).
3. Which statements are "special instructions" is not listed on this page.

#### FLG-7: Caveat, chained HL operations with literals (manual p. 64)

**Rule.** Chained operations on HL that include literal numbers can generate increment or decrement instructions, which do not affect the carry flag. The only flag affected is FC, which is set by the last true addition instruction. The only way to determine whether adding the literal created a carry out of bit 15 is to test the magnitude of the contents of HL at the end.

**Acceptance criteria.**
1. WHEN `HL+BC*4+3:HL` is compiled THEN the assembler SHALL generate this code, in this order:
```
HL+BC:HL HL*2:HL HL*2:HL HL+1:HL HL+1:HL HL+1:HL
```
2. WHEN that chain has executed THEN FC SHALL reflect the last true addition instruction (`HL*2:HL`), not the three increments.

**Open questions.**
1. The manual shows only this one example; the threshold at which a literal becomes increments rather than a true addition is on the arithmetic pages (p. 50 ff.), not here.

### Appendix: Signed versus unsigned arithmetic (manual pp. 65-66)

#### FLG-8: Comparisons are unsigned (manual p. 65)

**Rule.** In MOL/8080, comparisons of the relative magnitudes of two numbers always interpret those numbers as unsigned quantities, treating the sign bit as just another bit of data. A byte holds 0 to 255, a word 0 to 65535. The reason given is the complicated relationship between the true magnitude, FS and FC for signed numbers.

**Acceptance criteria.**
1. WHEN two numbers are compared by magnitude THEN they SHALL be interpreted as unsigned quantities, the sign bit being treated as just another bit of data.
2. A byte SHALL be considered to hold a number from 0 to 255, and a word a number from 0 to 65535.

**Open questions.**
1. The manual does not say which compare or conditional-jump statements this covers (see the program-flow chapter, p. 53 ff.).

#### FLG-9: Unsigned add and subtract, and the carry flag (manual p. 65)

**Rule.** Addition either overflows the register or does not (underflow cannot occur). Subtraction (including the compare instructions) either gives a result less than zero ("underflow") or a result in 0 to 255. If FC=0 the true result is in 0-255 and is correct as an unsigned integer. If FC=1: for addition, carry means overflow and the true result is 256 greater than the unsigned result; for subtraction, carry means underflow and the true result is 256 less than the unsigned result.

**Acceptance criteria.** (examples copied from the manual: hardware result, carry flag, true result)
1. WHEN an unsigned addition or subtraction leaves FC=0 THEN the true result SHALL be the hardware result (0-255).
2. WHEN an unsigned addition leaves FC=1 THEN the true result SHALL be 256 greater than the hardware result; WHEN an unsigned subtraction leaves FC=1 THEN it SHALL be 256 less.
3. 101 + 79 = 180, FC=0, true result 180.
4. 241 + 79 = 64, FC=1, true result 64 + 256 = 320.
5. 200 - 98 = 102, FC=0, true result 102.
6. 12 - 15 = 253, FC=1, true result 253 - 256 = -3.

**Open questions.** None. The page is explanatory and gives no MOL syntax.

#### FLG-10: Signed addition rules (manual p. 66)

**Rule.** When 8-bit operands are interpreted as signed two's complement numbers, the manual gives the table below (hardware result, resulting carry bit, and action to correct the signed result) and these rules:

```
 Formula            Hardware result          Resulting     Action needed
 for general        if all numbers are         carry       to correct the
   case             treated as signed           bit        signed result

 P + P = P            40 +     82 =  122          0             -----
 P + P = N            40 +     88 = -128          0           add 256
 P + N = P           112 +    -11 =  101          1             -----
 P + N = N            12 +    -15 =   -3          0             -----
 N + P = P           -15 +     16 =    1          1             -----
 N + P = N           -15 +     12 =   -3          0             -----
 N + N = P          -115 +   -115 =   26          1         subtract 256
 N + N = N            -1 +     -1 =   -2          1             -----
```
```
P+P           FC is always 0.  If FS=1, the true result is 256 greater.
N+N           FC is always 1.  If FS=0, the true result is 256 less.
P+N or N+P    The result is positive if FC=1, negative if FC=0.
```

**Acceptance criteria.**
1. WHEN two positive operands are added THEN FC SHALL be 0, and if FS=1 the true result is 256 greater than the hardware result.
2. WHEN two negative operands are added THEN FC SHALL be 1, and if FS=0 the true result is 256 less.
3. WHEN operands of different sign are added THEN the result is positive if FC=1 and negative if FC=0.
4. The eight table rows SHALL hold as printed. Examples: `40 + 88` gives hardware result -128 with FC=0 (add 256 to correct); `-115 + -115` gives 26 with FC=1 (subtract 256 to correct).

**Open questions.** None. The page is explanatory and gives no MOL syntax.

#### FLG-11: Signed subtraction rules (manual p. 66)

**Rule.** For subtraction, with the same table layout, the manual gives:

```
 P - P = P            12 -     10 =    2          0             -----
 P - P = N            10 -     12 =   -2          1             -----
 P - N = P            12 -   -110 =  122          1             -----
 P - N = N            12 -   -116 = -128          1           add 256
 N - P = P          - 12 -    120 =  124          0         subtract 256
 N - P = N          - 12 -     10 =  -22          0             -----
 N - N = P          - 12 -   -120 =  108          0             -----
 N - N = N          - 12 -    -10 =   -2          1             -----
```
```
P-N           FC is always 1.  If FS=1, the true result is 256 greater.
N-P           FC is always 0.  If FS=0, the true result is 256 less.
P-P or N-N    The result is positive if FC=0, negative if FC=1.
```
The manual stresses that the addition and subtraction rules are different, so one must always remember whether addition or subtraction was done.

**Acceptance criteria.**
1. WHEN a positive operand minus a negative operand is computed THEN FC SHALL be 1, and if FS=1 the true result is 256 greater.
2. WHEN a negative operand minus a positive operand is computed THEN FC SHALL be 0, and if FS=0 the true result is 256 less.
3. WHEN operands of the same sign are subtracted THEN the result is positive if FC=0 and negative if FC=1.
4. The eight table rows SHALL hold as printed. Examples: `12 - -116` gives hardware result -128 with FC=1 (add 256 to correct); `- 12 - 120` gives 124 with FC=0 (subtract 256 to correct).

**Open questions.** None. The page is explanatory and gives no MOL syntax. (The rows "N - P" print "- 12" with a space after the minus, as in the transcription.)

### Appendix: Instruction timing (manual p. 67)

#### TIM-1: Cycle counts by instruction type (manual p. 67)

**Rule.** The manual gives these cycle counts (the table is the complete content of the appendix):

```
Instruction type                                                  Cycles

Single-register transfers and HL:SP                                  5
Load/store one byte using indirect addressing through HL             7
Load/store one byte using direct addressing                         13
Load/store two bytes using direct addressing                        16

Load an immediate one-byte operand                                   7
Load an immediate two-byte operand                                  10
Store an immediate byte using indirect addressing through HL        10

Arithmetic or logical operation with operand in a register           4
Arithmetic or logical operation with operand in main storage         7
Add two bytes from a register pair or SP                            10

Increment or decrement a register, register pair, or SP              5
Increment or decrement a byte in main storage                       10

Push two bytes onto a stack                                         11
Pop two bytes from a stack                                          10
Swap HL with top of stack                                           18

Input/output on a port                                              10
Wait for interrupt (when the interrupt is already present)           7

Jump (including the flag test in a conditional jump)                10
Conditional jump not performed (note that no time is saved)         10

Call (including the flag test in a conditional call)                17
Conditional call not performed                                      11
Call to an interrupt subroutine                                     11

Return                                                              10
Conditional return                                                  11
Conditional return not performed                                     5

All other instructions:                                              4
        Shifts, operations on FC and FI, 0:A,
        NOT(A):A, DEC(A):A, swap HL and DE,
        PAUSE (no operation).
```

**Acceptance criteria.**
1. WHEN a cycle count is given for an instruction THEN it SHALL be the value in the table for that instruction type (for example `0:A` 4, `PAUSE` 4, a direct one-byte load or store 13, a direct two-byte load or store 16, a jump 10, a call 17, a push 11, a pop 10).
2. WHEN a conditional jump is not performed THEN the cycle count SHALL still be 10.
3. WHEN a conditional call is not performed THEN the cycle count SHALL be 11, and WHEN a conditional return is not performed THEN it SHALL be 5.

**Open questions.**
1. Does the assembler print or compute cycle counts at all? The manual's instruction-set listing (p. 72 ff.) has a "Cycles" column, but this appendix does not say the compiler produces it.
2. What is the cycle count of "Wait for interrupt" when the interrupt is not already present? (The manual gives only the already-present case, 7.)
3. The table says `PAUSE` takes 4 cycles. Page 61 (interrupt handling) adds that `PAUSE(n)` delays 4*n cycles; see TIM-3.

#### TIM-2: How the instruction-set listing is read (manual p. 71)

**Rule.** (Appendix "Machine oriented language instruction set", introduction.) The list on the following pages is meant to represent all of the instructions available to the programmer in MOL. To avoid excessive duplication, many instructions are shown in prototypical form using lower-case register names: `b` stands for any register from B to L and `bc` stands for BC, DE or HL. When the instruction is disassembled, the prototype registers are treated as if they had been coded in upper case. Prototype registers are never used to represent A and (HL), because those two operands have special properties. Literal operands are sometimes represented by `n` (8 bits) or `nn` (16 bits). Addresses are represented by `s` (a label in the program), `abs` (an absolute address) or `rel` (a relocatable address). Displacements from a base address are represented by `offset`. The page does not describe the listing columns. The header of the listing on p. 72 names them: MOL statement, Cycles, Bytes, Decimal object code, and a line of the generated object code as basic MOL instructions.

**Acceptance criteria.**
1. WHEN a listing line uses the prototype `b` THEN it SHALL stand for any register from B to L, and WHEN it uses `bc` THEN it SHALL stand for BC, DE or HL.
2. WHEN an instruction is disassembled THEN the prototype registers SHALL be treated as if they had been coded in upper case.
3. The prototype registers SHALL NOT be used to represent A and (HL).
4. A literal operand written `n` SHALL be 8 bits and `nn` 16 bits.
5. An address written `s` SHALL be a label in the program, `abs` an absolute address and `rel` a relocatable address. A displacement from a base address is written `offset`.

**Open questions.**
1. Which registers lie "from B to L"? (The manual does not list them; the registers chapter, p. 4, may. B, C, D, E, H, L is the likely reading.)
2. Does an operand written with a prototype name in a user's statement have to be one of the registers the prototype stands for, and is a statement using A or (HL) where `b` appears rejected? (The manual says only that prototypes never represent A and (HL).)
3. Lower-case `de`, and other symbols used in the listing (`m`, `x`, `y`, `abs1`, `abs2`, `*nn`), are not defined on this page. What do they mean?
4. What does "disassembled" refer to here? (Not explained.)
5. `offset` and `rel` are not defined further on this page.

#### TIM-3: PAUSE delay (manual p. 61; see also p. 67)

**Rule.** In the list of input/output and interrupt statements on p. 61, `PAUSE` delays for 4 cycles and `PAUSE(n)` delays for 4*n cycles. The timing table on p. 67 lists `PAUSE` (no operation) among the instructions that take 4 cycles.

**Forms.**
```
PAUSE
PAUSE(n)
```

**Acceptance criteria.**
1. WHEN `PAUSE` executes THEN it SHALL delay for 4 cycles.
2. WHEN `PAUSE(n)` executes THEN it SHALL delay for 4*n cycles.

**Open questions.**
1. Which values of n are allowed, and what code `PAUSE(n)` generates? (Not stated on p. 61; the interrupt-handling pages and the instruction-set listing may say.) This requirement may duplicate one in the interrupt-handling draft.

### Appendix: Error messages (manual pp. 68-70)

#### ERR-100: General handling of detected errors (manual p. 68)

**Rule.** When the MOL compiler detects an error in the source program, it produces one of the messages E101 to E122 (below) at the end of the program listing. If the ERRORS option is selected, any error detected before the END statement is encountered also causes a copy of the message to be printed just after the offending line. Any error occurring in the main location causes three PAUSE statements (three zero bytes) to be inserted in the object stream. Each message in the manual is followed by an "Action:" text that tells the user how to correct the error.

**Acceptance criteria.**
1. WHEN an error is detected THEN the assembler SHALL produce one of the messages E101 to E122 at the end of the program listing.
2. WHEN the ERRORS option is selected and the error is detected before the END statement is encountered THEN the assembler SHALL also print a copy of the message just after the offending line.
3. WHEN an error occurs in the main location THEN the assembler SHALL insert three PAUSE statements (three zero bytes) in the object stream.

**Open questions.**
1. Is the three-PAUSE insertion made once per error, and does it apply when the message says the statement was ignored? (Not stated.)
2. Are the "Action:" lines printed by the assembler, or are they documentation only? (Not stated.)
3. The messages contain `xxx`, `xxxxxx`, `xx`, `nn` and `#10`. The manual does not say that these are placeholders or what each is filled with. This is read as the offending text or number. `#10` appears only in E109 and E113 where the other messages use `xxx`; it is unexplained.
4. Does compilation continue after an error, is an object file still produced, and is there an exit status? (Not stated. Messages that say what was substituted or ignored imply continuation for those errors.)
5. What is "the main location" and what is the ERRORS option? (Defined in the compiler-directives chapter, p. 12 ff., not here.)

#### ERR-101: Missing semicolon at end of line (manual p. 68)

**Rule.** Message text: `E101  The original line contained no ending semicolon.` followed by `A semicolon has been supplied.` Issued when a source line has no ending semicolon. The compiler supplies a semicolon and continues. Action for the user: place a semicolon after the last statement on the line.

**Acceptance criteria.**
1. WHEN a line has no ending semicolon THEN the assembler SHALL issue E101 with the text above and SHALL treat the line as if a semicolon ended it.

**Open questions.**
1. Whether a line whose last statement is followed by a comment counts as having no ending semicolon is not stated here (see the source-format chapter).

#### ERR-102: Substitution string is null (manual p. 68)

**Rule.** Message text: `E102  The substitution string "xxx" is null.` followed by `The literal 1 has been substituted.` Issued when the substitution string xxx is null. The literal 1 is substituted. The quotation marks around xxx are part of the printed message. Action: correct the spelling or supply an equate statement.

**Acceptance criteria.**
1. WHEN a substitution string "xxx" has no definition (is null) THEN the assembler SHALL issue E102 with xxx as the string name and SHALL use the literal 1 in its place.

**Open questions.**
1. Does "null" mean undefined or defined as empty? (Not stated; the Action text suggests undefined.)

#### ERR-103: Invalid character (manual p. 68)

**Rule.** Message text: `E103  Character 'xxx' is not valid.` followed by `A blank has been substituted.` Issued when a source character is not valid. A blank is substituted. Action: use a standard MOL symbol for the character, or specify its value in decimal.

**Acceptance criteria.**
1. WHEN the source contains a character that is not valid THEN the assembler SHALL issue E103 with the character between single quotes and SHALL substitute a blank for it.

**Open questions.**
1. Which characters are invalid is defined in the source-program-format chapter (p. 7 ff.), not here. How a multi-byte character (see CHR-1) is shown in `xxx` is not stated.

#### ERR-104: Invalid operand, literal 1 substituted (manual p. 68)

**Rule.** Message text: `E104  xxx is not a valid operand.` followed by `The literal 1 has been substituted.` Issued when an operand is invalid. The literal 1 is substituted. Action: correct the form of the statement; if necessary look up the statement in the list of legal statements.

**Acceptance criteria.**
1. WHEN E104 is issued for an operand xxx that is not valid THEN the assembler SHALL substitute the literal 1 for it.

**Open questions.**
1. When is E104 (literal 1 substituted) issued rather than E106 (HL substituted) or E113 (nothing substituted)? The manual gives the same first line for E104 and E106 and does not distinguish them.

#### ERR-105: Invalid label (manual p. 68)

**Rule.** Message text: `E105  xxx is not a valid label.` Issued when a label is invalid. No substitution is stated. Action: remove any special characters from the label.

**Acceptance criteria.**
1. WHEN a label xxx is not valid THEN the assembler SHALL issue E105 with the label as xxx.

**Open questions.**
1. What does the compiler do with the label afterwards (ignored, or defined anyway)? Not stated.
2. What makes a label invalid? The label syntax is in the labels section (p. 8 ff.); the Action text mentions only "special characters".

#### ERR-106: Invalid operand, HL substituted (manual p. 68)

**Rule.** Message text: `E106  xxx is not a valid operand.` followed by `HL has been substituted.` Issued when an operand is invalid. HL is substituted. Action: as E104.

**Acceptance criteria.**
1. WHEN E106 is issued for an operand xxx that is not valid THEN the assembler SHALL substitute HL for it.

**Open questions.**
1. When is E106 issued rather than E104? See ERR-104; the manual does not say.

#### ERR-107: Label already defined (manual p. 69)

**Rule.** Message text: `E107  The label xxx has already been defined.` followed by `This attempted definition has been ignored.` Issued on a second definition of a label. The second definition is ignored (the first stays). Action: remove one of the two definitions.

**Acceptance criteria.**
1. WHEN a label is defined a second time THEN the assembler SHALL issue E107 and SHALL keep the first definition.

**Open questions.**
1. Whether this includes labels defined by equates or data definitions as well as statement labels is not stated.

#### ERR-108: Not defined as a label (manual p. 69)

**Rule.** Message text: `E108  xxx has not been defined as a label.` Issued when a referenced name is not defined as a label. No substitution is stated. Action: if a string or value substitution was intended, supply quotation marks around the symbol; check the spelling; if necessary, define the label.

**Acceptance criteria.**
1. WHEN a statement refers to a symbol xxx that is not defined as a label THEN the assembler SHALL issue E108.

**Open questions.**
1. What value is used in the object code for the unresolved reference is not stated. Whether the check is made at the point of reference or at the end (forward references) is not stated.

#### ERR-109: Not a valid statement (manual p. 69)

**Rule.** Message text: `E109  #10 is not a valid statement.` followed by `The statement has been ignored.` Issued when a statement is not valid. The statement is ignored. Action: correct the form of the statement.

**Acceptance criteria.**
1. WHEN a statement is not valid THEN the assembler SHALL issue E109 and SHALL ignore the statement.

**Open questions.**
1. What does `#10` in the message stand for? The message shows `#10` where other messages show `xxx`; the manual does not explain. The message text is reproduced as printed.
2. Does "ignored" also mean that no PAUSEs are inserted in the main location (see ERR-100)? Not stated.

#### ERR-110: More than one semicolon (manual p. 69)

**Rule.** Message text: `E110  The line contains more than one semicolon.` followed by `Any characters to the right of position nn have been ignored.` Issued when a line contains more than one semicolon. Any characters to the right of position nn are ignored. Action: remove any semicolons that occur within the statements or within the comment field.

**Acceptance criteria.**
1. WHEN a line contains more than one semicolon THEN the assembler SHALL issue E110 with nn and SHALL ignore the characters to the right of position nn.

**Open questions.**
1. Which position is nn: that of the first semicolon, the second, or another? Is the character at position nn itself ignored? Is "position" a column? (None of this is stated.)

#### ERR-111: Invalid register, A used (manual p. 69)

**Rule.** Message text: `E111  In the statement xxx, xxxxxx is not a` / `valid register.  Register A has been used.` (the message is printed on two lines, with two blanks after the period). Issued when a register in a statement is invalid. Register A is used instead. Action: correct the form of the statement.

**Acceptance criteria.**
1. WHEN a statement xxx names an invalid register xxxxxx THEN the assembler SHALL issue E111 with the statement and register text and SHALL substitute register A.

**Open questions.**
1. Is the message printed on two lines with the break shown? (The manual shows the break after "is not a"; whether it is part of the message is not stated.)

#### ERR-112: Invalid indexed branch (manual p. 69)

**Rule.** Message text: `E112  The indexed branch xxx is invalid.` followed by `The statement has been ignored.` Issued when an indexed branch is invalid. The statement is ignored. The Action text says to make sure that, in each label, all the letters must appear before all the digits; the alphabetic parts of the two labels must match; the numeric part of the first label must be 0.

**Acceptance criteria.**
1. WHEN an indexed branch xxx is invalid THEN the assembler SHALL issue E112 and ignore the statement.
2. The three conditions named in the Action text (all letters before all digits in each label; matching alphabetic parts; numeric part of the first label 0) SHALL be treated as the validity rules of an indexed branch, subject to open question 2.

**Open questions.**
1. The indexed-branch syntax is not given here (see the program-flow chapter).
2. Are the three conditions in the Action text the complete validity rules? (The manual states them only as advice.)

#### ERR-113: Invalid operand in statement (manual p. 69)

**Rule.** Message text: `E113  #10 is an invalid operand in xxx.` Issued when an operand is invalid in statement xxx. No substitution is stated. Action: correct the form of the statement.

**Acceptance criteria.**
1. WHEN an operand is invalid in a statement xxx THEN the assembler SHALL issue E113 naming the operand and the statement.

**Open questions.**
1. As in E109, `#10` as the first placeholder is unexplained. What is generated for the statement is not stated.

#### ERR-114: Specified data length too short (manual p. 69)

**Rule.** Message text: `E114  The specified data length of xx is less than the` / `actual data length of nn.  The specified length has` / `been ignored.` Issued when the specified data length xx is less than the actual data length nn. The specified length is ignored. Action: if the result is acceptable, delete the length specification to avoid the message; otherwise increase the length specification or shorten the constant list.

**Acceptance criteria.**
1. WHEN the specified data length xx is less than the actual data length nn THEN the assembler SHALL issue E114 with xx and nn and SHALL ignore the specified length.

**Open questions.**
1. What length is used once the specified length is ignored? (Presumably the actual length; not stated.)
2. Is the length in bytes or elements, and how is the actual length determined? (The data-definition syntax is in the compiler-directives chapter.)

#### ERR-115: No END statement (manual p. 70)

**Rule.** Message text: `E115  No END statement was found in the program.` followed by `A dummy END statement has been inserted.` Issued at the end of the source when no END statement was found. A dummy END is inserted. Action: add an END statement. The manual warns that unwanted source lines may have been compiled at the end.

**Acceptance criteria.**
1. WHEN the source ends without an END statement THEN the assembler SHALL issue E115 and SHALL behave as if an END statement had been present.

**Open questions.**
1. Is the copy-after-the-offending-line rule of ERR-100 applied to E115? (The error is detected after the last line, and there is no offending line.)

#### ERR-116: Invalid comparison (manual p. 70)

**Rule.** Message text: `E116  xxxxxx is not a valid comparison.` followed by `xxx has been substituted.` Issued when a comparison is invalid. The message names the substituted comparison in its second `xxx`; the manual does not say which comparison is substituted for which invalid input. Action: correct the form of the statement.

**Acceptance criteria.**
1. WHEN a comparison xxxxxx is not valid THEN the assembler SHALL issue E116, naming the invalid comparison and the substituted one.

**Open questions.**
1. Which comparison is substituted? (Not stated.)

#### ERR-117: Location already used (manual p. 70)

**Rule.** Message text: `E117  Location xxx has already been used in this program.` followed by `The statement has been ignored.` Issued when a location name is used twice. The statement is ignored. Action: rename one of the two locations; avoid duplicating the name of a standard location from the source library file.

**Acceptance criteria.**
1. WHEN a location name is used a second time THEN the assembler SHALL issue E117 and ignore the statement.

**Open questions.**
1. "Statement" presumably means the location header; its body treatment is not stated.

#### ERR-118: Constants outside main location (manual p. 70)

**Rule.** Message text: `E118  Constants can be used only in the main location.` followed by `The constants have been discarded.` Issued when constants are used outside the main location. The constants are discarded. Action: move the statement to the main location, or delete the constants.

**Acceptance criteria.**
1. WHEN constants are used outside the main location THEN the assembler SHALL issue E118 and SHALL discard the constants.

**Open questions.**
1. Whether the data area itself is still allocated is not stated.

#### ERR-119: Data area in main location without constants (manual p. 70)

**Rule.** Message text: `E119  The contents of data areas in the main location must be` / `specified.  Values of zero have been inserted.` Issued when a data area in the main location has no constant list. Zero values are inserted. Action: move the statement to a location outside the main location, or specify a constant list.

**Acceptance criteria.**
1. WHEN the contents of a data area in the main location are not specified THEN the assembler SHALL issue E119 and SHALL insert values of zero.

**Open questions.**
1. How many zero values are inserted? (Not stated; presumably the area's length.)
2. Does E119 count as an "error occurring in the main location" that inserts three PAUSEs (ERR-100)? Not stated.

#### ERR-120: File not in library (manual p. 70)

**Rule.** Message text: `E120  File xxx is not in the library.` Issued when an included file is not found in the source library. Nothing further is stated. Action: check the spelling; make sure the source library exists and begins on the correct page.

**Acceptance criteria.**
1. WHEN a file xxx named in an include is not in the library THEN the assembler SHALL issue E120.

**Open questions.**
1. What happens to the include (no code from it, presumably) is not stated. "Begins on the correct page" refers to the original storage medium and has no stated equivalent.

#### ERR-121: TITLE statement misplaced (manual p. 70)

**Rule.** Message text: `E121  The TITLE statement is incorrectly placed.` followed by `The statement has been ignored.` Issued when the TITLE statement is incorrectly placed. The statement is ignored. The Action text says the TITLE statement must appear before any code is generated. Action: make sure the TITLE statement appears before any code is generated.

**Acceptance criteria.**
1. WHEN the TITLE statement is incorrectly placed THEN the assembler SHALL issue E121 and ignore the statement.
2. WHEN a TITLE statement appears after code has been generated THEN it is incorrectly placed (per the Action text).

**Open questions.**
1. Do other misplacements (for example before the module header) also give E121? (Not stated.)

#### ERR-122: Invalid notation ignored (manual p. 70)

**Rule.** Message text: `E122  The notation xxxxxx is not valid and` / `has been ignored.` Issued when a notation is invalid. It is ignored. Action: correct the form of the statement.

**Acceptance criteria.**
1. WHEN a notation xxxxxx is not valid THEN the assembler SHALL issue E122 and ignore that notation.

**Open questions.**
1. What is a "notation"? (Not defined here.) The message says the notation is ignored; whether the rest of the statement is still compiled is not stated.

### Appendix: CPT-8000 character set (manual p. 100)

#### CHR-1: Byte classes of a screen character (manual p. 100)

**Rule.** A single character on the CPT-8000 screen may require several bytes in main storage. Individual bytes fall into four classes, and the bytes of one character are ordered in main storage as:

```
<prefix> <accent> <underscore> <character>.
```

All classes except `<character>` are optional. Membership is by decimal value:

```
<character>  = a byte in the range 32-175
<prefix>     = a byte in the range 176-191
<underscore> = byte 196
<accent>     = a byte in the range 240-255
```

**Acceptance criteria.**
1. WHEN the character is an underscored umlaut-a preceded by a hidden superscript code THEN the byte sequence SHALL be `181 242 196 97` (superscript 181, umlaut 242, underscore 196, lower case "a" 97).
2. WHEN the character is a simple umlaut-a THEN it SHALL be two bytes: `242 97`.
3. WHEN the character is a normal lower case "a" THEN it SHALL be the single byte 97 (its ASCII value).
4. WHEN a byte is 32 to 175 THEN it SHALL be classified as `<character>`; 176 to 191 as `<prefix>`; 196 as `<underscore>`; 240 to 255 as `<accent>`.

**Open questions.**
1. Bytes 0-31 (the control codes of CHR-2), 192-195 and 197-239 belong to none of the four classes. How are they classified? (Not stated.)
2. The manual says "the table on the pages which follow" gives the codes (umlaut 242, superscript 181, underscore 196, "a" 97). The manual ends with p. 100, so that table is not in it. Only the codes quoted in the example are available.
3. Must the assembler interpret these classes (for example in literal strings), or only the machine? Is a byte outside the classes an invalid character for E103? (Not stated.)

#### CHR-2: ASCII control codes (manual p. 100)

**Rule.** The manual lists the ASCII control codes 0-31 with these names (decimal, hex, name):

```
 0 00 Null code                        16 10 DLE or "LKEY"
 1 01 Start of header, "SOH"           17 11 DC1
 2 02 Start of text, "STX"             18 12 DC2
 3 03 End of text, "ETX"               19 13 DC3
 4 04 End of transmission, "EOT"       20 14 DC4
 5 05 ENQ                              21 15 NAK
 6 06 ACK                              22 16 SYN
 7 07 BEL                              23 17 End of text block, "ETB"
 8 08 Backspace, "BS"                  24 18 CAN or "SH"
 9 09 Tabulation                       25 19 End of medium, "EM"
10 0A Line feed, "LF"                  26 1A SUB
11 0B Vertical tab, "VT"               27 1B Escape, "ESC"
12 0C Form feed, "FF"                  28 1C FS
13 0D Carriage return, "CR"            29 1D GS
14 0E Shift out                        30 1E RS
15 0F Shift in                         31 1F US
```

**Acceptance criteria.**
1. The ASCII control codes SHALL have the decimal values, hexadecimal values and names in the table above (0 to 31).

**Open questions.**
1. Does the assembler accept these names as symbols, or use them anywhere? (The page only gives the table.)
2. Which MOL symbols exist for control characters ("standard MOL symbol", E103)? (On the source-format pages, not here.)


# Part 2. The tool

These requirements are about `mol80asm` as a program. The manual describes the language and,
in passing, the original compiler's listing (SRC-18, ERR-100, STK-9). It does not describe a
command line or file formats.

#### TOOL-1: Modules, linking and relocation
**Rule.** A module (one source file, MOD-1) is the unit of compilation. Modules reach each other
through external entry points (DIR-8) and are placed by a linker (the manual mentions the linker
on p. 36, for `LOCATION('DUMMY',256)`). Per the user: most CPT code had to be relocatable, and a
call within a segment was written differently from a cross-segment call through the bank-0
dispatcher. `mol80asm` assembles several modules into one image and records the relocation
information a linker needs.

**Acceptance criteria.**
1. WHEN several source files are given THEN the assembler SHALL assemble each as a module and
   link them into one image, with each module's labels local to it and external entry points
   shared.
2. WHEN a module's code contains addresses of its own labels THEN the assembler SHALL be able to
   report them as relocations.
3. WHEN the CPT modules re-created in `mt/` are assembled THEN the image SHALL match the CPT
   program disk byte for byte (`mt/README.md`).

**Open questions.**
- The object-module and linker formats of the original toolchain, and how a location (DIR-23)
  maps to a placement in the image.
- How the intra-segment versus cross-segment call distinction is written (the user remembers it
  exists; the manual's CALL forms are FLW-1).

#### TOOL-2: Outputs
**Acceptance criteria.**
1. WHEN assembly succeeds THEN the assembler SHALL write a binary image of the generated bytes.
2. WHEN requested THEN the assembler SHALL write a listing pairing each source line with its
   address and generated bytes, followed by the error messages (ERR-100) and the symbol table
   (SRC-18).
3. WHEN requested THEN the assembler SHALL write a transpilation to standard Intel 8080 assembly,
   so its output can be cross-checked with another assembler.
4. WHEN requested THEN the assembler SHALL compare every generated byte with a memory image and
   report the differences (`--compare`).
5. WHEN assembly fails THEN the assembler SHALL exit with a non-zero status and SHALL NOT write a
   partial binary as if it were complete.

#### TOOL-3: Diagnostics
**Acceptance criteria.**
1. WHEN an error is found THEN the assembler SHALL report it with the manual's message number
   and text (ERR-101 to ERR-122) where one applies, and with the source file, line and column.
2. WHEN a source has several independent errors THEN the assembler SHALL report as many as it
   can in one run.
3. WHEN the manual gives no message for an error THEN the assembler SHALL still report it, with
   a message of its own that is clearly not one of the manual's numbers.

#### TOOL-4: The encoding is data-driven and checked against the manual
**Acceptance criteria.**
1. WHEN the instruction encodings are defined THEN they SHALL be a single reviewable data
   structure.
2. WHEN the tests run THEN every row of [instruction-set.tsv](instruction-set.tsv) whose form can
   be instantiated SHALL assemble to the row's object code (placeholders filled with sample
   values), and its byte count SHALL match the row's.
3. WHEN a row is known to be inconsistent (instruction-set.md, "Checks") THEN the test SHALL say
   which reading it follows.

#### TOOL-5: Existing sources
**Rule.** The sources written for earlier versions of `mol80asm` (CP/M in `cpm/`, the monitor
study in `monitor/`, the MT re-creation in `mt/`, `mol80asm/examples/`) use forms the manual
spells differently or doesn't have (for example the logical operators, `ORG`, `DB`, `DW`, `EQU`,
`VAR`). They are to be converted to the manual's language.

**Acceptance criteria.**
1. WHEN a converted source is assembled THEN it SHALL produce the same bytes as before the
   conversion, unless a difference is deliberate and documented.

#### TOOL-6: Every instruction-set row is a test case
**Acceptance criteria.**
1. WHEN the test suite runs THEN it SHALL check each of the 424 rows of instruction-set.tsv
   (TOOL-4), and SHALL report rows it cannot instantiate separately from rows that fail.


# Part 3. Open questions that block implementation

Each of these is also in the requirement named. They need a decision (from other evidence, or
by choice) before the part of the assembler they affect can be built. Everything else in the
requirements can be built as written.

1. **`CALL(n)`** (FLW-1). The appendix prints `205 n` (CALL) with 3 bytes and 17 cycles; the
   instruction scans give `CALL(0)`-`CALL(7)` as the one-byte restarts (RST), which
   `mol80asm` implements now and the CPT code uses.
2. **FS synonyms** (FLW-3, FLW-6). The synonym table on p. 54 puts `FS=1?` with "sign
   positive" (`FSP?`); the flags appendix (p. 61) says FS=1 is negative.
3. **A conditional statement whose statement is not a jump** (FLW-4, FLW-11). The manual
   gives the form `lexp? stmt` and the parenthesised sequence, but no encoding of the skip
   (the appendix's `bc=de<A>? /s` uses an unexplained `*end`).
4. **Byte order of `(BC):DE<A,BC>`** (WM-3). The text (p. 33) and the appendix (p. 75)
   disagree.
5. **What happens after an error** (ERR-100 onwards). The manual says the messages are listed
   and three PAUSE bytes are inserted in the main location (DIR-31); it doesn't say whether
   the object is still produced.
6. **The linker and object format** (TOOL-1, DIR-23 to DIR-27, DIR-8): how locations, `WORK`,
   `'DUMMY'` and external names become an image.
7. **Forms the chapters define but the appendix doesn't list** (OQ-G2 in Part 1, e.g. the
   general indexed stores, the fast aligned stores, `-2:HL`, `n,n:BC`): their encoding has to be
   derived from the expansion the text gives.
8. **Conditional compilation** (DIR-29): the condition syntax beyond the examples, nesting and
   how conditions are set.
9. **The standard symbols** (DIR-14): only some are listed on pp. 1-23.
10. **`DEC(A):A`** (ARI-16) has no object code in the appendix.
11. **The indexed jump** (FLW-18): `'GN JUMP'` or `'GNJUMP'`, the count byte, and the byte
    count.
12. **Compare operands 256 and 257** (FLW-9) printed in one-byte compares.
13. **Error numbers for illegal forms.** The manual rarely ties a message to a specific case;
    TOOL-3 criterion 3 covers the rest.
14. **Forms `mol80asm` supports that the manual doesn't have**, such as `ORG`, `DB`, `DW`,
    `EQU`, `VAR`, `/('name')` jump-table slots, `(HL+n)` fields with the CPT's run-time
    helpers, and `A<n?` spellings: keep as extensions, or drop in favour of the manual's forms
    (LOCATION, `B.`/`W.`/`P`/`BP`, `==`, the comparison forms of FLW-7 to FLW-13). See
    [gap-analysis.md](gap-analysis.md).

## Decisions (user, after the gap analysis)
- **Q1 `CALL(n)`**: RST for a literal 0-7 (the p. 53 text), absolute CALL for any other number.
- **Q2 FS**: p. 61 wins. `FS=1?` is sign negative (`FSM?`, 250); `FS=0?` is positive
  (`FSP?`, 242). The CPT disk bytes agree.
- **Q3 `lexp? stmt`** with a non-jump statement: an inverted conditional jump past the
  statement.
- **Q4 `(BC):DE<A,BC>`**: the appendix order (p. 75: 10 95 3 10 87), first byte to E, second
  to D (the 8080's low-byte-first order). The p. 33 text is taken as a misprint.
- **Q5 errors**: the manual's recovery for each message (substitutions, three zero bytes in the
  main location); list every message, still write the output, exit with a nonzero status.
- **Q6 linker**: relocatable objects as an option, with a linker/loader that places locations
  and binds external names; absolute image output stays available.
- **Q7 extensions**: the manual always wins. Forms the manual doesn't have are removed and the
  sources converted; absolute placement moves to the linker.
- **Q8 `;`**: enforced as in the manual (E101 supplies a `;`, E110 ignores the rest of the line,
  both insert three zero bytes in the main location). Sources are converted; a label-only line is
  `LABEL ;`; comment continuation lines are `*` lines with the text at column 39.
