# The CPT Multitasking Monitor (MT), re-created in MOL80

These files are MOL80 source for the CPT's Multitasking Monitor as it is on the program disk
`cpt.img` (`.kiro/specs/cpt8000-emulator/cpt.td0`). They were written from the running system
and compile to the same bytes: all 1,207 bytes of code and constants match the system's memory
as loaded. (The Monitor's variables are storage locations, which the loader fills with zeros.)

| File | Contents | Addresses |
|---|---|---|
| `MTLIB.MOL` | Source library (`FILE('name')`): equates, and the storage the modules share ('MT TIMER', 'MT TASK', 'MT STOP FLAGS', 'MT BANK POOLS') | (no code) |
| `MTVECT.MOL` | The jump table every program calls the Monitor through | 0040H–006FH |
| `MTCORE.MOL` | Page pool, task switch, clock interrupt, resources, task exit/link, bank select, task start; storage 'MT PAGE POOL' | 0F72H–12DDH, 14F0H–1508H |
| `MTSERV.MOL` | Alert, trap, STOP check, wait; storage 'MT SERVICES DATA' | 151AH–1631H, 1690H–169BH |
| `DEMOVEC.MOL`, `DEMO.MOL` | A demo system built on the Monitor (below) | 0000H–0037H, 1700H–18ADH |
| `mt.lnk`, `demo.lnk` | Link scripts: where the linker puts each module and location, and the addresses of the CPT run-time's indexed load and store routines | |

```
cd mt
cargo run -p mol80asm -- --lib MTLIB.MOL --link mt.lnk --entries --map MTVECT.MOL MTCORE.MOL MTSERV.MOL
```

To check them against the real system, dump memory as start-up begins (the code is loaded and
the Monitor's storage is still zero), then compare:

```
python tools/td0.py .kiro/specs/cpt8000-emulator/cpt.td0 --raw disk/cpt.img
cargo run --release -p cpt-run -- --cpt-boot disk/cpt.img 40000000 0x0D98 40000 disk/mem0.bin
cd mt
cargo run --release -p mol80asm -- --lib MTLIB.MOL --link mt.lnk --compare ../disk/mem0.bin MTVECT.MOL MTCORE.MOL MTSERV.MOL
```

`cargo test -p cpt-run --test mt_demo` compiles them with the demo and runs it.

## The entry points

Programs call the Monitor through the jump table at 0040H, from any bank. Code inside the
Monitor's own segment calls its routines directly (`CALL 11B4H`, not `CALL 0058H`). MTALERT is
on a real listing page; MTALLOC, MTBREAK, MTWAIT, MTSTOP and MTRESOURCE are the user's; names
marked * are invented.

| Slot | Routine | Name | Does |
|---|---|---|---|
| 0040H | 0D98H | | start-up (not re-created) |
| 0043H | 1243H | MTBANK* | select bank A for the running task, return the previous bank |
| 0046H | 12DEH | | far call (not re-created) |
| 0049H | 12AFH | MTINIT* | make the caller the first task (start-up calls it once, slice 0) |
| 004CH | 1257H | MTSTART* | start a task: DE = entry, HL = its parameter, A = time slice, BC = stack top or 0 |
| 0052H | 1143H | MTBREAK | give the processor to the next task in the ring |
| 0058H | 11B4H | MTRESOURCE | resource byte at HL: A = 0 take (wait), 1 try, 2 free |
| 005BH | 0F72H | MTALLOC | page pool, command in A: 0 allocate (wait), 1 allocate if 6 free, 2 release H, 3 count, 4/5 the bank's pool first |
| 005EH | 1603H | MTWAIT | sleep H seconds + L hundredths, letting other tasks run |
| 0061H | 151AH | MTALERT | sound alert A (a task plays it; the caller goes on) |
| 0064H | 15C1H | MTTRAP* | stop: save the registers and the caller's address, loop for ever |
| 0067H | 15DEH | MTSTOP | check STOP flag A (at 04F1H + A): wait while STOP is pending, then return 0 resume or 1 cancel |
| 006AH | 10F2H | MTPOOL* | set up the page pools (start-up) |
| 004FH, 0055H, 006DH | | | unused: `RET` |

## A system of its own: the demo

`DEMOVEC.MOL` and `DEMO.MOL` build a small system on the Monitor with no CPT program at all.
The main program sets up the page pool and the 100 Hz clock and makes itself the first task
(MTINIT). It then starts three tasks:
- **a beeper**, which sounds alert 1 three times a second apart (MTALERT, MTWAIT);
- **two writers**, which print three lines each. They share the printer through a resource
  byte (MTRESOURCE) and give the processor away (MTBREAK) after each line, so their lines
  alternate.

Each task ends by returning, and MTEXIT frees its stack page. When all three have ended, the
main program prints a last line and sounds alert 3.

```
cd mt
cargo run --release -p mol80asm -- --lib MTLIB.MOL --link demo.lnk --bin demo.bin DEMOVEC.MOL MTVECT.MOL MTCORE.MOL MTSERV.MOL DEMO.MOL
cargo run --release -p cpt-run -- --cpt-boot demo.bin 30000000 --program
```

`--program` runs a binary on the emulated CPT hardware from 0000H, with no disk. Its report
shows the speaker's tones and the printout; with no print-wheel table in memory, the
characters are taken as ASCII. `cargo test -p cpt-run --test mt_demo` checks both: the
alternating lines, and the four alerts.

**What the Monitor needs from a system**, so it could run on other 8080 hardware:
- **A clock on RST 7**, ideally 100 Hz (MTWAIT counts 100 ticks to the second), acknowledged
  by writing 80H to port 00H. On another machine, change MTTICK's acknowledge.
- **RAM at fixed addresses**: 04A3H–04A9H (the tick count, the bank, the running task),
  04F1H–04FAH (STOP flags, only if MTSTOP is used), 016CH–016EH (bank pool set-up; zero means
  no bank pools), and its own code and storage at 0040H–006FH, 0F72H–169BH.
- **Bank select on port 03H**, used by MTBREAK, MTEXIT and MTBANK. With everything in bank 0,
  it always writes 0. A machine without banks needs nothing there, or the `OUT`s removed.
- **The 8253's counter 0 on a speaker** (ports 1CH/1FH), for MTALERT only.
- **The field routines at 0070H–00A9H** (segment 05 on the CPT), but only for the bank pools.
  With the configuration at zero they are never called, so the demo doesn't have them.
- **Task code at MTSTART (1257H) or above**. The clock never switches a task out below it, so
  code below it runs without being interrupted by another task. That's how MTRESOURCE's
  test-and-set works without `DI`.

What it doesn't give: priorities, waiting queues (every wait polls by calling MTBREAK), and
interrupt-driven wake-ups. An interrupt handler can only set a byte that a task polls, as the
keyboard interrupt does with the STOP flags.

## How it works (what the source shows)

- **Tasks** are a ring of 11-byte control blocks, each at the top of its task's stack (layout
  in `MTLIB.MOL`). 04A8H points to the running task's block. MTBREAK saves SP and the bank,
  follows the link, selects the next task's bank and returns on its stack: round robin, no
  priorities.
- **The clock interrupt** (RST 7, 100 Hz) counts ticks at 04A6H (carries ripple down into
  04A5H, 04A4H…) and the task's slice. When the slice was used up it reloads it and switches,
  **unless the interrupted code is below MTSTART (1257H)**. So everything below 1257H cannot
  be switched out: the interrupt handlers, the page pool, the switch, the resources. That is
  why MTRESOURCE's test-and-set needs no `DI`. When the switch is skipped, that slice is lost
  (it was already reloaded).
- **A task ends by returning**: MTSTART puts MTEXIT under its entry point. MTEXIT unlinks the
  block, switches, and releases the stack page if MTSTART allocated it.
- **Every wait polls**: MTRESOURCE, MTALLOC (no free page), MTSTOP and MTWAIT loop calling
  MTBREAK. Waiting tasks stay in the ring; there is no queue of waiters.
- **The page pool** keeps a byte per page: 0 = in use, else the next free page (1 ends the
  list). On cpt.img it is pages 27H–4EH (40 pages, map at 26BBH). Each bank also has a small
  pool of its own near the top of 8000H–FFFFH (pages F4H, F3H, F6H up to FFH for banks 1, 2,
  3), a list linked through each free page's first word. Callers always pass DE = 0100H; the
  pool ignores it. Releasing (command 2) returns A = 1 whether or not it released anything.
- **MTALERT** starts a task that plays the alert's tones on 8253 counter 0 (ports 1CH/1FH),
  sleeping with MTWAIT for each tone's length. A second alert while one plays is dropped
  (its resource byte is only tried). Alerts: 0 short beep (1333 Hz, 0.05 s), 1 two rising tones
  (2000 Hz 0.1 s, 1000 Hz 0.25 s), 2 silence, 3 the error beep (1600 Hz then 1333 Hz, 0.1 s
  each), 4 a low tone (256 Hz, 0.25 s).

## What running it showed

Watched in `cpt-run --cpt-boot` from power-on through IN RC-L1 (130M cycles, 65 s):

- **Almost everything runs as one task**: the start-up context, made a task by MTINIT with a
  slice of 0. Four other tasks started and ended (P = xxFAH, a block at the top of an allocated
  page): alert tasks. The editor, filer and keyboard are not separate tasks.
- 4,936 clock ticks and 64,506 switches: almost all switches are voluntary, from the polling
  loops above.
- The boot's two tones (2000 Hz for 0.1 s, then 1000 Hz for 0.25 s) are MTALERT 1.
- **The flags MTSTOP checks are STOP flags** (a print, then STOP; see "The STOP flags" in
  `program-disk.md`). The keyboard interrupt sets all ten to 1 the moment STOP is pressed. The
  STOP handler's `Resume Cancel` menu then writes 0 to all of them (resume), or 2 to the chosen
  unit's pair (cancel). A print runs as two tasks, the printer driver and a feeder that copies
  the document, and each checks its own byte of the pair. MTRESOURCE can't do this job, for
  four reasons:
  - a resource is owned, and taking or trying it sets it to 1;
  - a STOP flag is only looked at, so a check must not change it;
  - it has three values, so the answer (resume or cancel) travels with it;
  - it is set for every task at once from an interrupt, and each task acknowledges it on its
    own.

## The MOL80 spelling

The source is MOL as the 1980 manual defines it (`.kiro/specs/mol80-assembler/`). The layout is
CPT's: labels in column 1 (a label longer than 6 characters on a line by itself, followed by
` ;`), statements from column 8 ending before column 39, comments from column 39 (a long one
continues on `*` lines with the text at column 39), nothing past column 75 (80 for `*` lines),
and `RTN` on a line by itself.

How the Monitor's parts are written:

- **Storage at fixed addresses** is labels in named locations (`LOCATION('MT TASK');`,
  `MTCUR W;`), shared through the source library with `FILE('MT TASK')` and placed by the link
  script. `MTCUR:HL` loads the word (LHLD); `P(MTCUR):HL` is its address (LXI). The tick count
  is the manual's own library example, `FILE('MT TIMER')` with `TIMER B.5; TIMERL B;` (p. 23):
  TIMERL is the byte at 04A6H that counts 10 ms ticks, and its carries ripple down into TIMER.
- **The jump table**: each slot is an `ENTRY('MTWAIT');` followed by its JMP written as data,
  `B(195) P('MTWAIT CODE');`, because a jump to an external name is not a MOL statement
  (p. 14). Callers outside the Monitor write `CALL('MTWAIT')` and reach the slot (005EH); the
  routine's own entry point is `ENTRY('MTWAIT CODE')`.
- **Fields of a control block** through HL use the manual's general indexed forms:
  `5(HL):A` is `CALL('XILA') BP(5)`. The link script binds 'XILA' ... 'XISHL' to the CPT
  run-time's vectors at 0070H–00A9H, which gives the bytes on the disk.
- **The clock handler** starts with `ENTRY(7)`; the linker puts its JMP at 0038H.
- **Tests of A against zero** are written `0:FC<F> FZ=1?` (ORA A; JZ), as the CPT code does.
  The manual's `A=0?` compiles to the same two instructions.

The names of the routines, labels and locations are the user's or invented (README, MTVECT.MOL),
except MTALERT, 'MT TIMER', TIMER and TIMERL, which are in the manual. The module and file
names are invented too; CPT's own were like `001A040.MOL` (segment, variant, module number).
