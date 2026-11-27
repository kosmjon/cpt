# MOL80 Notes

## Modules and Segments
Module is a .mol file containing MOL80 code.  It is the smallest compilation unit.
Normally a logical grouping of related (sub)routines. It enforces scoping rules re: internal and external entry points.

One or more compiled modules link together to form a Segment. Modules in a segment are related
and form a major part of the system, e.g., segment 10 Control Page Printing, 12 is Filing System and 26 is Hyphenation Tables.

Segments can have variants. For examples segment 42 is system messages and has 23 variations to cover the various international languages.

## General Rules
* statements cannot begin in column 1
* statements cannot continue from one line to the next
* statements cannot contain blanks except as part of a literal string
* statements cannot have unbalanced parenthesis
* literal strings 'string' are used to declare module titles, file names and external ENTRY points 
to include a ' in a literal string double it:  'string''s'

## Labels
* Any statement that causes code to be generated or storage allocated may have a label
** labels must begin in column 1 and are generally 6 characters long in uppercase so that statements can begin in column 8 and comments in column 39.
** can be longer than 8 chars if alone on a line
** must be followed by at least one blank and optionally a semi-colon
** must begin with a letter

## Column Layout (by convention)
* Labels column 1
* Statements column 8
* Comments column 39
* Code nor comments can extend past column 75
* lines starting with * may extend to column 80

## Symbol Table
* Printed at end of compilation
* each label is printed next to a list of the line numbers that reference it
* up to 19 chars is reserved per label to allow external entry point names which need additional info
* If more than 19 chars is used label is printed on its own line

## Instruction Chaining Examples
(BC):A:(DE)  same  as (BC):A A:(DE)

## Simple Macros
DE+2:DE expands to two incr DE instructions

## Directives

### Title
TITLE('module name');

### OPTION

### Entrypoints
** External form for EP referenced from other modules

ENTRY('external name')

** Interrupt Form

    ENTRY(0-7)

Internal form
{label} ENTRY;

## Equate
symbol==integer-expr

Equate                  Reference           Substitution
CR==12;                 "CR"                12
LF==10;                 "LF"                10
THIRTY=="(4+CR*2)";     "THRITY"            30
TEN==10;                "TEN"               10
TEN==A.H;               "TEN"               10
TEN=="LF";              "TEN"               10
TEN==1010.B;            "TEN"               10
TWELVE=="(CR-2/2)";     "TWELVE"            12
Letter#X=='x';          TABLE("Letter#X"):A TABLE(120):A
Dipthong=='ph';         "Dipthong":DE       112,104:DE
$MASK==11111110.B';     A**"$MASK":A        A**254:A
Unequal==FNZ;           "Unequal"? /GO      FNZ? /GO
L(P1)==P(ENDP1-P1);     "L(P1)":A           P(ENDP1-P1):A   

## Integer constants
decimal 9999
hex 16.H
binary 1001011.B
ascii char 'A'
previously equated symbol  "CR"


* CALL

Call internal ep
    CALL(name)

Call External EP

    CALL('external name')

* LOCATION
Location statements are used to reserve 



FIlename conventions:
{0..2 segment}{A-Z variant}{module 000-999 by 20}.mol
e.g. 012A000.MOL   1st module of segment 12 (filing system)

Variants:
A - std 8xxx
B - 6xxx (smaller screen, less memory)
P - Phoenix (bitmapped graphics display)

## Secondary Source files (includes)

## Conditional Compilation 

if .PHOENIX and not(CPT6000)
endif  * not 100% sure about this...