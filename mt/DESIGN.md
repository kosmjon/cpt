# The Multitasking Monitor (MT): design, and how to build one for the RCA 1802

Part 1 describes the CPT's Monitor as it is, independent of the 8080: the data structures, the
algorithms and the rules that make it work. Part 2 maps that design onto the RCA CDP1802 under
SCRT (Standard Call and Return Technique). Part 2 is a proposed design. Nothing in it has been
assembled or run. Part 1 is taken from `MTDEFS.MOL`, `MTCORE.MOL`, `MTSERV.MOL`, `MTVECT.MOL`
and `README.md` in this folder; the sources assemble to the bytes of the real system.

Conventions: "word" is 16 bits. Addresses and page numbers are hexadecimal. A "page" is 256
bytes, and a page number is the high byte of its address.

---

# Part 1. The design

## 1.1 What it is

A small cooperative and preemptive round-robin multitasker, about 1.2 KB of code:

- Tasks form a ring. Each has a control block (TCB) and its own stack.
- A 100 Hz clock interrupt gives each task a time slice. A task can also give up the processor
  at any time (MTBREAK).
- There are no priorities and no wait queues. Every wait (resource, page, sleep, flag) is a
  loop that calls MTBREAK until its condition holds.
- A pool of 256-byte pages supplies task stacks and general buffers.
- Services built on that: binary-semaphore resources, sleep, a sound task (MTALERT, specific
  to the CPT's speaker), a STOP-flag check (specific to the CPT's print jobs), a trap.

Nothing here needs a memory manager, a task-state field, or an interrupt-controller feature
beyond one periodic interrupt. That is why it ports well.

## 1.2 What the Monitor needs from the machine

| Need | CPT's choice | Notes |
|---|---|---|
| Periodic interrupt, ideally 100 Hz | RST 7, acknowledged by writing 80H to port 0 | MTWAIT assumes 100 ticks per second |
| Fixed RAM for a few globals | 04A3H-04A9H | clock, running task, bank |
| A way to make a short test-and-set indivisible | The clock never switches out code below `MTSTART` | see 1.5 |
| RAM for the page pool | pages 27H-4EH on the program disk | any contiguous range |
| Optional bank select | port 03H | not needed on a flat machine |
| Optional speaker | 8253 counter 0 | only MTALERT uses it |

## 1.3 Data structures

### Globals

| Name | Size | Meaning |
|---|---|---|
| MTCUR | word | Address of the running task's TCB |
| MTCLOCK | 4 bytes, most significant first | Tick count. Low byte is the last. Each tick increments the low byte, and a carry ripples toward the first byte |
| MTBANKNO | byte | Running task's bank (optional) |
| PLLOCK | byte | Resource byte guarding the pool |
| PLMAP | word | Map address minus first pool page, so `PLMAP + page` is that page's map byte |
| PLFIRST, PLLAST | bytes | First and last page number in the pool |
| PLHEAD | byte | First free page number |
| PLCOUNT | byte | Number of free pages |

### Task control block (TCB)

The TCB is at the top of the task's stack page, and the task's stack grows down from just below
it. The CPT layout is 11 bytes (offsets from the TCB's P pointer, which is the address of the
last saved-SP byte):

```
P-5,P-4  previous block      P-3,P-2  next block      P-1,P  saved SP
P+1      bank                P+2      ticks left      P+3    time slice
P+4      length (11)         P+5      keep-page flag (1 = do not free the stack page)
```

The field order is not important. What matters is the content: previous, next, saved stack
pointer, ticks left, slice, keep-page flag, and (optionally) bank. `MTCUR` points at the running
task's TCB.

### The ring

A circular doubly linked list. `next` is the task served after this one. `MTLINK` inserts a new
block immediately after the running task, so a new task runs at the caller's next switch.

### The page pool

- One map byte per page, indexed by page number. 0 means in use. Any other value is the page
  number of the next free page. 1 ends the list. (So page 1 is never a pool page.)
- `PLHEAD` is the first free page and `PLCOUNT` the free count.
- The map itself sits in the first bytes of the pool range, followed by the pages.
- Callers pass the page size in DE. It is ignored. Pass 0100H for compatibility.

## 1.4 The services

### MTSTART: start a task

Inputs: entry point (DE), a parameter delivered in HL, time slice in A, stack top in BC or 0.

1. If BC = 0, allocate a page (MTALLOC 0) and use its top as the stack top, and record keep-page
   = 0. Otherwise keep-page = 1.
2. Carve the TCB from the top of the stack. Slice = min(A, SLICEMAX = 99). Ticks left = slice.
3. Build the initial stack below the TCB so that a normal switch into the task starts it:
   the task's registers are DE = entry, HL = parameter, and the top-of-stack return address
   is `MTEXIT`. When the entry code returns, it returns into `MTEXIT`.
4. Link the block after the running task.
5. Return with all caller registers kept.

The new task starts in the caller's bank. A slice of N lets a task run N+1 ticks (see MTTICK).

### MTINIT: make the caller the first task

Called once at start-up with a slice in A. Builds a TCB just below the caller's current stack,
makes a ring of one (previous = next = itself), sets `MTCUR`, keep-page = 1, and continues the
caller on the stack below the TCB. The first task may never exit (the ring would be empty).

### MTBREAK: give up the processor

1. Save the running task's stack pointer (and bank) in its TCB.
2. `MTCUR` := `next`.
3. Load the new task's bank and stack pointer.
4. Return on the new stack. This resumes the new task wherever it last left off (a return
   address on its stack).

MTBREAK keeps no registers. The caller pushes what it needs. Every blocked task is parked in
the same way, so a task switched out by the clock and a task that called MTBREAK look alike.
In the 8080 code that holds because the interrupt handler pushes registers and then *calls*
MTBREAK.

### MTTICK: clock interrupt

1. Save A, BC, DE, HL. Acknowledge the interrupt device.
2. Increment `MTCLOCK` (rippling the carry).
3. Take `ticks left` from the running TCB. If it is non-zero, decrement it and finish. If it
   was zero, reload it from `slice` and mark "switch wanted".
4. If a switch is wanted **and** the interrupted code is not in the non-switchable region
   (1.5), call MTBREAK. Otherwise skip the switch. That slice is lost.
5. Restore registers and return from interrupt.

Consequences: the task that is running the Monitor's own core code is never preempted in the
middle of it, and a task with slice 0 is switched out on every tick.

### MTEXIT: a task finishes

Reached by returning from the task's entry code. In order:

1. Unlink the running TCB: `prev.next := next`, `next.prev := prev`.
2. `MTCUR` := `next`; load its stack pointer and bank.
3. **While already on the next task's stack**, if keep-page = 0, free the dead task's stack page
   (MTALLOC 2, the page of the TCB).
4. Return to the next task (as MTBREAK's last step).

Step 3 must come after the stack switch: the page being freed held the stack in use until then.

### MTRESOURCE: a binary semaphore in one byte

Input is the address of a byte (0 = free) and a command:

| Cmd | Action |
|---|---|
| 0 | Take. While the byte is non-zero call MTBREAK and look again. Then set it to 1 |
| 1 | Try. If free, take it and return 0. Otherwise return 1 at once |
| 2 | Free. Store 0. No owner check |

The test-and-set in cmd 0/1 must not be interrupted by a task switch (1.5).

### MTALLOC: the page pool

| Cmd | Action |
|---|---|
| 0 | Allocate. If none free, release `PLLOCK`, MTBREAK, take it again, and retry. Returns the page |
| 1 | Allocate only if `PLCOUNT` >= PLRSRV (6). Otherwise return 1 at once |
| 2 | Release the page in H. Ignore a page outside the pool or already free. Always returns 1 |
| 3 | Return `PLCOUNT` |
| 4, 5 | Same as 0, 1 but from the bank's own pool first (banked machines only) |

The pool is guarded by `PLLOCK` (taken with MTRESOURCE while it works), not by interrupt masking.
Allocation: `PLCOUNT--`, `page := PLHEAD`, `PLHEAD := map[page]`, `map[page] := 0`.
Release: `map[page] := PLHEAD`, `PLHEAD := page`, `PLCOUNT++`.

### MTPOOL: start-up

Given the free memory range (HL = first byte, BC = length): put the map at the start, round the
first page up, reserve enough map bytes to cover the remaining pages, build the free list in
page order (each map byte = next page, the last = 1), and set the variables. If fewer than 5
pages result, stop (loop forever).

### MTWAIT: sleep

Input: H seconds, L hundredths. Let other tasks run until that many ticks have passed. Counts
`L` ticks against the low byte of `MTCLOCK` (unsigned difference, so wrap-around is harmless),
then `H` rounds of 100 ticks. Keeps all registers. Because it uses only the low byte for each
leg, one leg may not exceed 255 ticks.

### Application-specific services

- **MTALERT** starts a task that plays a table of tones and sleeps with MTWAIT for each. A
  resource byte makes a second alert drop while one plays. It shows how a service starts a task
  and ends it by returning. Replace the tone generator with whatever the target has (for the
  1802, the Q line).
- **MTTRAP** saves the registers and the caller's address, then loops forever.
- **MTSTOP** checks a flag byte indexed by A: 0 go on; 1 wait (MTBREAK in a loop) until it
  changes, then clear it and return flag-1 (0 resume, 1 cancel). Not a resource, because it is
  only looked at, has three values, and is set for all tasks at once from an interrupt.

## 1.5 The atomicity rule

The 8080 has no atomic test-and-set. MT solves this without disabling interrupts: the clock
handler never switches tasks when the interrupted address is below `MTSTART`, and every piece of
code that touches shared structures (the pool, the resources, the ring, the switch) is placed
below `MTSTART`. Task code, and the services that can wait, are above it.

The rule that carries over to any port is: **the Monitor's shared-structure code must not be
interleaved with another task's use of the same structures.** How to enforce it is a porting
decision (see 2.4).

## 1.6 Measured behavior on the CPT

Over a boot to the filer: almost everything runs as one task. Four other tasks came and went
(alert tasks). 4,936 ticks and 64,506 switches, so nearly all switches are voluntary, from the
polling loops.

---

# Part 2. Building it on the RCA 1802

## 2.1 Assumptions

- The standard RCA SCRT (confirmed, 2.12), with these assignments: R2 stack pointer (X = 2), R3
  program counter (P = 3), R4 the SCALL routine, R5 the SRET routine, **R6 the linkage
  register**, and **RF.1 used by SCRT to hold D** while it works. SCRT keeps no other state.
- Banked memory, as in Part 3: low memory is always mapped (common), and a window in the upper
  half shows one bank at a time. The window's base address and the bank port are assumed to match
  the CPT's (8000H-FFFFH); change them in Part 3 if not.
- A 64 Hz source (a tick every 15.625 ms) wired to the `/INT` pin through a latch (see 2.8 and
  2.12).
- All RAM after start-up, which begins from a shadow ROM (2.13).
- Everything is big-endian: the 1802 loads the high byte first (`LDA`) and so does this design.
- **A 4 MHz CPU clock** (the target). The 1802 takes 16 clocks for most instructions, so one
  instruction takes 4 µs. Times in this document are given at 2 MHz; at 4 MHz, halve them. 4 MHz
  needs a CDP1802B/BC (or 1804/1805/1806); the CDP1802A is rated only to 3.2 MHz at 5 V. Check
  the datasheet of the part you use.

## 2.2 Register allocation

| Reg | Use | Context |
|---|---|---|
| R0 | The switch's PC (2.5). **Not available for DMA** | not saved |
| R1 | Interrupt PC (hardware sets P=1 on interrupt) | not saved |
| R2 | Stack pointer, X = 2. **Always a valid stack** | in TCB |
| R3 | Task program counter. **Tasks always run as P = 3** | saved |
| R4 | SCALL PC | not saved: never switched out while P = 4 (2.4) |
| R5 | SRET PC | not saved: never switched out while P = 5 (2.4) |
| **R6** | **SCRT linkage: holds the return address inside a called routine** | **saved** |
| R7-RE | Free for tasks and for the Monitor's scratch | saved on preemption |
| RF | RF.1 is SCRT's temporary for D. RF.0 is free, but a far call overwrites it (3.4) | saved |

Why R6 and RF.1 matter to a task switch:

- A task that calls MTBREAK with SCALL has its return address in R6 when the switch happens. R6
  is live state, and the next task will use R6 for its own calls. So **R6 must be part of every
  saved context**. In the voluntary path MTBREAK pushes it itself (2.5). In the preemptive path
  it is in the full frame.
- RF.1 holds D only inside SCALL, SRET, FARCALL and FRET. The clock never switches a task out
  there (2.4), so RF.1 is dead at every switch. It is saved anyway, as part of RF.
- A new task's initial R6 must be the address of MTEXIT, so the task's final `SRET` lands there
  (2.6).
- The Monitor's own scratch registers should be R7-RE only. Not R6, not RF.1.

Rules the task code must follow (add them to your task-writing notes):

1. R2 is a valid stack at every instruction. The interrupt handler pushes onto it at any time.
2. Tasks run as P = 3 with interrupts on. Nothing in a task or in the Monitor's routines turns
   interrupts off. Only the interrupt handler and the stack-pointer load in the switch run with
   `IE = 0` (2.4).
3. Each task's stack needs room for a full frame (about 30 bytes), plus the interrupt handler's
   own use, plus its own needs. The 256-byte page minus the 11-byte TCB leaves about 245.

## 2.3 Interrupt mechanics of the 1802 (used below)

On `/INT` with `IE = 1` the hardware does: `T := (X,P)`, `X := 2`, `P := 1`, `IE := 0`. The
interrupted program counter is left in its own register (R3, or R4/R5 inside SCALL/SRET).
Nothing else is saved. To resume, the handler ends with `RET`, which pops a byte from `M(R(X))`
into X,P, increments R(X) and sets `IE := 1`. The usual idiom:

```
ISR     DEC  R2             ; entered with P=1, X=2, IE=0. Skip M(R2) first:
        SAV                 ; the interrupted code may be using it as a temporary
        ...                 ; (FARCALL does, 3.7)
EXIT    LDXA                ; pops end here, last pop is the saved X,P byte
        RET                 ; resume the interrupted code; R1 now points at the next byte
        BR   ISR            ; ...which is where the next interrupt will execute
```

`RET` increments R1 past itself, so the byte after it must be a branch back to the handler's
start. The handler has two exits (2.8), and both end this way.

`DIS` and `RET` both load X,P from the byte at `M(R(X))` and increment R(X). `DIS` clears IE and
`RET` sets it. With X set to the running PC, each takes the byte after it, so `SEX R0, DIS,
DB 20H` turns interrupts off and carries on as X = 2, P = 0, and `SEX R1, RET, DB 20H` leaves the
handler for P = 0 with interrupts on (2.8).

## 2.4 The atomicity rule on the 1802

The 8080 design keeps interrupts on almost everywhere. Its clock handler simply refuses to
switch tasks when the interrupted address is below `MTSTART`, and all the code that must not be
switched out sits below that address (1.5). The 1802 port does the same.

**The rule.** The clock handler switches the interrupted task out only if both hold:

1. **P was 3.** The CPU saved X,P in T when it took the interrupt, and the handler's `SAV` puts T
   on the stack, so P is the low nibble of that byte. Tasks always run as P = 3. Any other P
   means the CPU was in SCALL (P = 4), SRET (P = 5) or the Monitor's switch (P = 0, 2.5), and
   none of those may be switched out.
2. **R3 is outside the core region.** The core region is a range of whole pages,
   `COREPG1`-`COREPG2`: link all the core routines contiguously, page-aligned, and define the two
   equates from the first and last page they occupy. When P was 3, R3 is the interrupted PC, so the test is one `GHI R3` and
   two compares of the page number.

No dispatch table and no self-modifying code are needed, because P = 3 is the only case where
the handler needs the PC, and then it is in R3.

**The core region** holds everything that must not be interleaved with another task: MTBREAK,
MTEXIT, MTINIT, MTLINK, MTRESOURCE, MTALLOC and MTPOOL, FARCALL, FRET and FNONE, and LOADSEG's
segment-table update. It is the 1802's equivalent of the 8080's code below `MTSTART`. Code in it
runs with interrupts on. An interrupt there is serviced at once (the UART, the clock count), but
the clock handler does not switch tasks.

- Core code may be long, because it delays only task switches, not interrupts. It must not wait,
  though. A wait (`MTRESOURCE` take with the byte held, `MTALLOC` with no pages) calls MTBREAK,
  which switches voluntarily.
- A skipped switch loses that slice (it was already reloaded), as on the 8080.
- P = 4 and P = 5 never being switched out is also why the switch needs to save neither R4 nor R5:
  at every switch they hold their entry addresses.

**Where interrupts are still off:**

- **In the interrupt handler**, from entry until it either returns or hands the switch over to
  P = 0 with interrupts on: about 30 instructions (2.8).
- **Around the stack-pointer load in the switch** (2.5): R2 is loaded one byte at a time, and an
  interrupt between the two halves would push onto a half-formed address. That is 4 instructions,
  plus the `DIS` and `RET` around them.

The clock must still be latched (2.12), because a tick can arrive inside those windows.

## 2.5 The context switch

Two frame kinds exist on a parked task's stack, so that cheap voluntary switches stay cheap. A
byte on top of the stack tells the restore code which one it has.

**The stack convention**, which every frame and every pop below follows:

- At task level R2 points at the **free byte**, as in SCRT: a push is `STXD`, and a pop is
  `INC R2` before the first byte and `LDXA` for the rest.
- Every frame starts with a **gap byte**: the byte that was the task's free byte when the frame
  was started. It is not written. Directly below it is the **T byte**.
- **The TCB's saved SP** points at the free byte below the frame's last byte (the kind byte).
  That is R2 after the last `STXD`.
- **The restore** does `INC R2` and `LDXA` to read the kind byte, then `LDXA` for every
  following byte. The last `LDXA` leaves R2 on the T byte, and `RET` then reads T and leaves R2
  on the gap byte, which is the task's free byte again.

Frames are listed in push order (the first push is at the highest address).

**Kind 0, voluntary** (task called MTBREAK with SCALL). The task already has D and the other
registers arranged however its caller wanted, because MTBREAK keeps none.

```
R6 high, R6 low  MTBREAK's return address (SCALL put it in R6): STXD, STXD
gap byte         DEC R2
T byte           the constant 23H (X=2, P=3): LDI 23H, STXD
R3 high, low     the address in MTBREAK where the task resumes (after its "SEP R0")
kind byte        0
```

Restore: `INC R2`, `LDXA` (kind), `LDXA, PLO R3`, `LDXA, PHI R3`, `RET`. The task resumes in
MTBREAK with R2 on the gap byte (its free byte), so MTBREAK pops its R6 the SCRT way
(`INC R2, LDXA, PLO R6, LDX, PHI R6`) and does `SEP R5` (SRET).

**Kind 1, preemptive** (clock handler) and a task's initial frame:

```
gap byte         the task's free byte at the interrupt; the handler starts with DEC R2
T byte           SAV (no decrement: R2 is left on T)
D                DEC R2, STXD
DF               LDI 0, SHLC (D := DF), STXD
R7 high, low     the handler's scratch register: GHI R7, STXD, GLO R7, STXD
R3, R6, R8-RF    high then low byte each, pushed by the switch at P = 0
kind byte        1
```

Restore after the kind byte, all with `LDXA`: RF … R8, R6 and R3 (low byte, `PLO`, then high
byte, `PHI`), R7 the same way, then DF (`LDXA, SHR`: bit 0 back into DF), then D (`LDXA`), which
leaves R2 on T. Then `RET`.

R4 and R5 are not saved: a task is never switched out while P = 4 or 5 (2.4), so at every switch
they hold the SCALL and SRET entry addresses. The handler's no-switch exit (2.8) pops R7, DF and
D the same way. MTSTART's initial frame (2.6) uses exactly this layout.

**The switch routine** runs as **P = 0** with interrupts on. It cannot run as P = 3, because it
loads R3 for the next task. It cannot run as P = 1 with interrupts on, because an interrupt
would take R1 over. With R0 as its PC, an interrupt during the switch is serviced normally. The
clock handler sees P = 0 and doesn't switch (2.4).

- **Preemptive entry.** The handler has pushed T, D, DF and R7 with interrupts off. It sets R0
  to the switch and leaves with `SEX R1, RET, DB 20H`, which turns interrupts on and continues
  at P = 0 (2.8). The switch then pushes the rest of the kind 1 frame.
- **Voluntary entry.** MTBREAK (P = 3, called with SCALL, in the core region) pushes R6 and the
  kind 0 frame, sets R0 to the switch, and does `SEP R0`.

The routine (pseudocode, all at P = 0 with interrupts on except where marked):

```
  [preemptive only: push R3, R6, R8-RF, then kind 1]
  M(MTCUR).savedSP := R2                    ; the TCB fields
  M(MTCUR).bank := MTBANKNO
  MTCUR := M(MTCUR).next
  R7 := M(MTCUR).savedSP                    ; into a scratch register first
  SEX R0, DIS, DB 20H                       ; interrupts off
  GHI R7, PHI R2, GLO R7, PLO R2            ; R2 := the new stack, never half-formed
  SEX R0, RET, DB 20H                       ; interrupts on
  MTBANKNO := M(MTCUR).bank, then write it to the bank port (3.8)
  INC R2, LDXA                              ; the kind byte
  if kind = 1: pop RF, RE, ..., R8, R6, R3, R7, then DF, then D (see the kind 1 restore above)
  else:        pop R3
  RET                                       ; R2 on T: X,P := T, IE := 1, back in the task
```

Popping with interrupts on is safe, because each pop moves R2 up one byte at a time, so R2 is a
valid stack at every instruction. A nested interrupt pushes below R2, into bytes already popped.

**A stack load without DIS.** If even the 4-instruction window is too much, keep the bottom 16
bytes of every stack page unused (a guard zone, which also catches overflow), and load R2 in
three steps: `PLO R2` with 10H, then `PHI R2` with the new page, then `PLO R2` with the new low
byte. At each step R2 points 16 bytes above the bottom of a stack page, so a nested interrupt
pushes into a guard zone. This requires every task stack to be a whole page, including the
first task's (MTINIT).

The cost of a kind 1 save and restore is about 50 instructions each way. At 2 MHz that is about
0.4 ms per direction, almost all of it with interrupts on. Voluntary switches are cheap. Since
polling waits dominate, this is a good trade.

## 2.6 Starting and ending a task

`MTSTART` builds, at the top of the stack page, below the TCB (in address order, high to low):

```
TCB (11 bytes)
dummy word       (the "caller's R6"; popped by the task's final SRET)
gap byte         the task's free byte once it runs; any value
kind-1 frame     T=23H, D=0, DF=0, R7=0, then R3 = entry, R6 = MTEXIT, R8 = parameter (HL),
                 R9 = entry (DE), RA-RF = 0, kind byte 1, in the order of 2.5
```

It sets the TCB's saved SP to the free byte below the kind byte. The gap byte matters: after
the restore's `RET`, R2 points at it, so the task's final `SRET` (`INC R2` first) pops the dummy
word, as it should. When the switch restores this frame, the
task starts at `R3 = entry` with the parameter in R8, and when its code does `SRET`, SRET moves R6
(`MTEXIT`) into R3 and pops the dummy word into R6. So **the SCRT return mechanism, with R6, is what
delivers a finished task to `MTEXIT`**. The entry code must therefore end with a normal `SRET`
(as any SCRT routine does) and be entered as if called.

`MTEXIT` is in the core region and runs as P=3 with interrupts on. It unlinks the TCB, sets
`MTCUR` to the next, and loads the next task's R2 with the same short `DIS` window as the switch
(`SEX R3, DIS, DB 23H` ... `SEX R3, RET, DB 23H`). Now on the new stack, it frees the dead page
with MTALLOC (command 2) if the TCB's keep-page flag is 0. It then sets R0 and does `SEP R0`
into the switch's restore half (bank, pops, `RET`, 2.5). That is, `MTEXIT` is the switch without
the save.

MTALLOC is called here on the next task's stack with MTCUR already advanced, so it must not
wait. Command 2 doesn't wait unless `PLLOCK` is held, and `PLLOCK` is never held across a switch:
the pool code is in the core region, and MTALLOC 0 frees it before it calls MTBREAK (1.4).

`MTINIT` carves the TCB from the caller's stack (`R2 - 11`), makes the self-linked ring, sets
`MTCUR`, and continues on the stack below it. Make the first task something that never ends.

## 2.7 Register mapping for the API

| 8080 | 1802 | Use |
|---|---|---|
| A | D | command, slice, results (SCRT preserves D through SCALL via RF.1) |
| HL | R8 | pointers, page, parameter |
| DE | R9 | entry point, page size |
| BC | RA | stack top |

Services are entered with `SCALL`. A fixed jump table (three bytes per slot, `LBR routine`, same slot
numbers as `MTVECT.MOL`: 0040H, 0043H, ...) lets programs call a Monitor that moves between
builds: `SCALL 0052H` is MTBREAK.

**Every service except MTBREAK preserves R7-RE**, apart from the registers it returns results in.
MTBREAK keeps no registers, because its voluntary frame doesn't save them (2.5). So every service
that can wait (MTRESOURCE take, MTALLOC 0, MTWAIT, MTSTOP) pushes the registers it uses before it
calls MTBREAK, and pops them after.

## 2.8 Clock

The 1802 has no timer. Options, in order of preference:

1. An external 64 Hz source (a counter, a crystal divider, or a 555) into `/INT`, with a latch
   cleared by an `OUT` or `INP` in the handler. This matches the CPT's "write 80H to port 0".
2. The 1802's `Q` or an `EF` line driven by a divider, polled in the idle loop. Only works if
   some task polls often. Not recommended.

Handler outline. Everything here runs with interrupts off, so keep it short: about 30
instructions, roughly 0.25 ms at 2 MHz.

```
EXIT:  INC R2, LDXA, PLO R7, LDXA, PHI R7      ; pop R7
       LDXA, SHR                               ; pop DF
       LDXA                                    ; pop D; R2 is now on T
       RET                     ; pops T: back to the interrupted code, IE = 1, R1 -> ISR
ISR:   DEC R2, SAV             ; P=1, IE=0. Skip the free byte (the gap), T below it
       DEC R2, STXD            ; push D
       LDI 0, SHLC, STXD       ; push DF
       GHI R7, STXD, GLO R7, STXD              ; push R7: the frame of 2.5 so far
       UART waiting?  move the byte to the receive ring (3.10)
       timer latch set?  if not, go to EXIT
       clear the latch         ; INP (stores at M(R2), the free byte: harmless) or an OUT
                               ; with X pointing at a constant (OUT increments R(X))
       increment MTCLOCK (4 bytes, carry ripple)
       ticks-left logic of 1.4 step 3 using MTCUR: no switch wanted -> EXIT
       saved T: low nibble /= 3 -> EXIT                     ; not a task (2.4)
       GHI R3: inside COREPG1-COREPG2 -> EXIT               ; in the core (2.4)
       R0 := the switch (2.5)
       SEX R1, RET, DB 20H     ; interrupts on, on to P = 0; R1 -> the next byte
       BR  ISR                 ; so the next interrupt starts with this branch
```

The handler uses only D, DF and R7 before it decides, which is why only those go on the stack
with interrupts off. The switch saves the rest at P = 0 with interrupts on. R7 is the handler's
only pointer, so the tick work (MTCLOCK, the slice) is done through R7, with the free byte at
M(R2) as a one-byte temporary where an operand is needed. Both exits leave R1 pointing at ISR:
the no-switch `RET` because ISR follows it, the switch hand-off through its `BR ISR`.

**The tick rate is 64 Hz**, one tick every 15.625 ms, against the CPT's 100 Hz. Define it once,
as `TICKS_PER_SEC: equ 64` in a shared include, and use only that. What changes from the CPT:

- **MTWAIT** takes H seconds and L **ticks** (1/64 s, L below 64), not hundredths. It waits L
  ticks, then H legs of 64 ticks, each leg measured against MTCLOCK's low byte as in 1.4. Converting hundredths to
  ticks would need a multiply and a divide on every call, and the tick is the real resolution
  anyway. A second is 64 ticks. Being a power of two, seconds and ticks split with shifts:
  `ticks >> 6` and `ticks AND 3Fh`.
- **Tone lengths** in MTALERT's table, and every other delay ported from CPT code, are given in
  ticks. For example, the CPT's 0.25 s (25 hundredths) is 16 ticks.
- **SLICEMAX** stays 99 ticks, which is now about 1.5 s instead of 1 s. Nothing depends on the
  exact limit.
- **Time slices** are counted in ticks, so each lasts 15.6 ms instead of 10 ms. A slice of 0
  still means a switch on every tick, at most 64 preemptive switches a second.
- **Overhead** is lower. A preemptive switch costs about 100 instructions, about 0.8 ms at 2 MHz,
  which is about 5% of a tick at worst, against about 8% at 100 Hz.
- **Latency is unchanged** (3.10). It depends on how long interrupts are off, not on the tick rate.

## 2.9 Page pool

Ports directly. The 1802's page is its natural unit (the page number is a register's high byte,
`PHI`). `MTALLOC` returns the page in R8 with the low byte 0. Map, free list, reserve and
`MTPOOL` follow 1.3 and 1.4 unchanged. The pool code is in the core region (2.4), so no task
switch interleaves with it, and `PLLOCK` can be kept exactly as on the 8080.

## 2.10 Pitfalls found by reading the 8080 code

- MTEXIT frees the stack page after switching stacks, not before.
- The clock's slice logic runs a task slice+1 ticks, and a slice of 0 switches on every tick.
- `MTRESOURCE` free (cmd 2) has no owner check. A task can free a byte it never took. That is used
  deliberately (a byte that starts held and is freed by another task).
- A wait and a held lock: `MTALLOC 0` releases `PLLOCK` before it calls MTBREAK, otherwise no other
  task can free a page.
- Pool command 2 reports success even when it ignored the page.
- When the first task (MTINIT) exits, the ring is empty and the system is lost.
- `MTWAIT` takes its tick difference from the low byte only, so each leg is 1-255 ticks.
- The skipped switch loses its slice (the counter was already reloaded).

## 2.11 Build and test plan

Build in this order, testing each:

1. Clock tick: increment `MTCLOCK` from the ISR and watch it. Verify DF, D and all registers survive.
2. `MTINIT` + `MTBREAK` between two tasks that print alternately (voluntary switches only).
3. Preemption: two tasks with busy loops that never call MTBREAK, slice 0. Verify both run and that
   the registers they hold across ticks are intact. Include loops that call SCALL/SRET and
   FARCALL at a high rate, and check that no switch ever happens with P /= 3 or with R3 in the
   core region (count skipped switches in a debug byte).
4. `MTSTART`/`MTEXIT`, with `BC = 0` and the page pool.
5. `MTRESOURCE`, `MTALLOC`, `MTWAIT`.

The CPT's demo (`DEMO.MOL`, `mt_demo.rs`) is the acceptance test to copy: a beeper task and two
writer tasks that share a printer through a resource and alternate lines, ending when all three
finish.

## 2.12 Decisions

1. **SCRT** is the standard RCA one: R4 SCALL, R5 SRET, R6 linkage, RF.1 holding D.
2. **SCRT keeps no other state.** The frames in 2.5 are complete.
3. **The clock runs at 64 Hz** (2.8), and **its interrupt must be latched.** `/INT` is level-sensitive and is only sampled
   between instructions while IE = 1. A timer pulse that comes and goes while interrupts are off
   (in another interrupt's handler, or the switch's stack load) would be lost. A flip-flop set by the
   timer's edge holds `/INT` low until the handler clears it (an `OUT` or `INP` decoded to a
   port), so a tick that arrives while interrupts are off waits until they come back on. The
   handler must clear the latch, or it re-enters at once. A 74xx74, or a CDP1878 counter-timer or
   CDP1877 interrupt controller (both latch their requests), will do.
4. **Memory is all RAM after start-up, using a shadow ROM** (2.13).
5. **The bank hardware** (port, window, number of banks, value written) is defined by the target
   project, not here. Read "the bank port" and "the window" in Part 3 as references to it.

## 2.13 Start-up from a shadow ROM

At reset the 1802 sets P = 0 and R0 = 0000H, so it needs code at 0000H. A shadow ROM provides it:
reads come from the ROM and writes go to the RAM underneath, until the ROM is switched off for
good. After that, all of memory is RAM, including the Monitor, its tables and the jump table.

1. Running from ROM, copy the image to itself: for each address, read the byte (from ROM) and
   write it back to the same address (into RAM). Copy everything that must survive: the Monitor,
   SCRT, FARCALL and FRET, the jump table, the interrupt handlers and any loader.
2. Switch the ROM off. The next instruction is fetched from RAM at the same address, so the copy
   must be complete first, and it must include the code doing the switch.
3. From here on, code and data in common memory are writable. Set up R1 (the interrupt PC), R2,
   R4 and R5. Move to P = 3 (load R3, `SEP R3`), because R0 becomes the switch's PC (2.5). Then
   set up the page pool (MTPOOL) over the free RAM, then MTINIT, then the timer, then enable
   interrupts (`SEX R3, RET, DB 23H`).
4. The loader places the segments in their banks and fills the segment and function tables
   (3.13).

Because the whole of common memory is RAM, MTPOOL's 5-page minimum is not a concern. Size the
pool from what remains after the Monitor, the tables and the stacks of tasks that never end.

If the shadow switch is triggered by a memory access rather than an I/O instruction, make sure
nothing in step 1 triggers it early. Reset leaves IE = 1 with X = 0 and P = 0, so the first
instructions at 0000H should be `DIS, DB 00H` (X,P := 0,0 from the byte after `DIS`, IE := 0).

---

# Part 3. Banks, segments and the far call (FCALL)

## 3.1 The model

- **Memory.** Low memory is common: always mapped, in every bank. A window (assumed 8000H-FFFFH)
  shows one bank at a time, chosen by writing its number to the bank port. Bank 0 is the low
  memory; banks 1 and up appear in the window.
- **Segments.** Code is built as segments. Each has a number, a load address, and a list of public
  entry points numbered 0, 1, 2 and so on. A segment lives in one bank (1 and up). Code in common
  memory is the Monitor's, reached through its jump table with SCALL, not through segments.
- **Callers know only (segment, function).** No code outside common memory knows which bank
  any segment is in, its own included. Only the segment table in common memory knows.
- **A far call** (the `FCALL` macro, 3.5, which calls the routine FARCALL) calls function f of
  segment s from anywhere, to anywhere. Inside a segment, code uses plain SCALL.

This is the CPT's scheme (`program-disk.md`, "Segments, banks and functions"): a far call is
`CALL 0046H` followed by segment and function bytes; a 4-byte entry per segment in a table at
0174H gives a present flag, the bank, and the address of the segment's function table. The
dispatcher saves the caller's bank, selects the callee's, calls, and restores the bank when the
function returns. A call to a segment that is not present returns at once.

## 3.2 What lives in common memory

All of these must be in common memory, because a bank switch would hide them:

- FARCALL, FRET, SCALL, SRET, the interrupt handlers, the switch, and the whole Monitor core.
- The segment table and the function tables.
- **Every task stack and TCB.** FARCALL keeps the caller's bank and return on the stack, and the
  stack must still be there after the swap. So stack pages come from the common page pool.
  The CPT's per-bank pools (MTALLOC 4 and 5) are only for data used inside one bank.
- **Any buffer passed between segments in different banks.** A pointer into the caller's window
  means nothing to a callee in another bank. Arguments and results pass in registers (D, R7-RE)
  or in common memory.

## 3.3 Tables

All tables are in common memory and are filled by the loader when it places segments.

**Segment table:** one page-aligned page, `SEGFT`, for segments 0-127. `SEGFT + s` holds the
high byte of segment s's function table address and `SEGFT + 80H + s` the low byte. Splitting by
byte lets FARCALL index with `PLO` and no arithmetic. A high byte of 0 means the segment is
**absent**: the build defined it as missing, and calls to it do nothing (3.7).

**Function table** (one per segment):

```
+0      bank, 1 and up (0 is reserved: FARCALL leaves the window alone, as for an absent segment)
+1      number of functions n
+2      function 0 entry, high, low
+4      function 1 entry, high, low
...     (high byte 0 = an empty slot)
```

A segment that is present but has no such function (number >= n, or an empty slot) is a build
error, and FARCALL traps (3.7).

You describe the segment as a bank plus offsets to each entry point. The loader turns each offset
into an address once (load address + offset) when it places the segment, so FARCALL doesn't add
the base on every call. If segments always load at the window base, the offsets can be
linked as addresses and the loader only fills in the bank.

## 3.4 Calling convention

A far call is an ordinary SCALL to a common-memory routine, FARCALL, with the target named in
the next word:

```
        SEP  R4          ; SCALL
        DW   0046H       ; the far-call slot of the jump table: LBR FARCALL
        DW   fn          ; high byte = segment (0-127), low byte = function
        ...              ; returns here, in the caller's bank, D = the callee's D
```

The SCALL goes to a fixed slot in the jump table rather than to FARCALL itself, so that the
macro (3.5) can contain the address as a constant and FARCALL can move between builds. 0046H is
the CPT's far-call slot. The `LBR` in the slot costs one long-branch instruction. The jump table
is outside the core region, so a task can be switched out on the slot's `LBR`. That is harmless:
nothing is borrowed until FARCALL starts.

That is 5 bytes per call site, and no register is reserved beyond SCRT's own. Hide it behind a
macro (3.5).

**Why the inline bytes are safe.** The bytes are in the caller's bank, which is still mapped when
FARCALL starts, and FARCALL runs in common memory. FARCALL reads both bytes *before* it selects
the callee's bank. After that it never looks at the caller's bank again.

**What would break.** A plain SCALL into another bank leaves R6 pointing at the caller's code.
The callee's SRET would then jump to that address with the callee's bank in the window. FARCALL
prevents this by giving the callee `R6 = FRET`, a common-memory routine. The callee's ordinary
SRET goes to FRET, which restores the caller's bank and then does the real return. The callee
needs no special code and does not know it was called far.

**How FARCALL reaches the callee.** FARCALL runs as P=3, so it cannot load R3 with the entry
address itself. Instead it puts the entry address in R6, pushes the address of FRET, and executes
`SEP R5`. SRET then does what it always does: R3 := R6 (the entry), R6 := the popped word (FRET),
`SEP R3`. The callee starts as if FRET had called it with SCALL.

**R5 as FARCALL's pointer.** FARCALL needs one 16-bit pointer besides R6. Between SCRT calls, R5
always holds SRET's entry address, a constant. FARCALL uses R5 as its pointer and loads the
constant back before it hands over. **FARCALL is in the core region** (2.4), so the clock never
switches a task out while R5 is borrowed. Interrupts stay on throughout. Interrupt handlers don't
use SCRT, so they never notice R5.

Preserved across a far call: D (through RF.1, as in SCRT), R2, R4, R5, R6 (restored on return)
and R7-RE. Changed: R3 (the PC), RF.0, RF.1 (SCRT's own temporary) and DF. The callee sees its
arguments in D and R7-RE exactly
as the caller left them.

## 3.5 The macro and the names (Asm/02 and Link/02)

Asm/02 has no general macros, but its `.op` directive defines a new opcode as a byte pattern.
In the pattern, hex digits are literal nybbles and `W1` emits the first word argument. Its own
sample defines SCALL as `.op "CALL","W","D4 H1 L1"`. The far call is the same with the slot
address fixed and the function number appended:

```
.op "FCALL","W","D4 00 46 W1"     ; SEP R4, DW 0046H, DW fn
```

```
        FCALL ED_INSERT
```

The `.op` line lives only in FARDEFS.INC (3.14), so it is defined once. Check the expansion once in a listing (`-l`): it must be
`D4 00 46` followed by the segment byte and then the function byte.

**FARDEFS.** Callers name only the function, so every caller needs the number for each name.
FARDEFS is an include of equates, one per public entry point:

```
; FARDEFS.INC: generated from SEGMENTS.DEF. Do not edit.
SEG_EDIT:   equ  0Ch
ED_INSERT:  equ  0C00h            ; segment 0Ch, function 0
ED_DELETE:  equ  0C01h            ; segment 0Ch, function 1
SEG_FILER:  equ  12h
FI_OPEN:    equ  1200h
```

**Function tables.** Each segment's function table (3.3) lists the entry addresses in the same
order. The address of each entry is known only after Link/02 has placed the segment's code.

Both have to agree on one thing, the order of the functions, and that order must never change for
a published function. Writing them by hand means keeping two lists in step in different files.
"Generate" means keeping **one** list, a small definition file, and producing both from it:

The list is `SEGMENTS.DEF`, and a build tool, SEGTOOL (3.14), writes FARDEFS.INC and every
function table from it. The tool also writes the load list and the card image, and refuses a
build that would renumber a published function. Each segment is linked with its function table
at its start, and the loader copies the table into common memory when it loads the segment
(3.13).

The equate syntax above follows Asm/02's `label: equ value`. Check it, and whether `.op` takes a
symbol defined by `equ`, against your Asm/02 version.

Neither the opcode nor the equates say anything about banks. The bank appears only in the
function table, which the loader fills. A segment can move to another bank, or into common
memory, without changing any caller. Function numbers must stay fixed once published, because
callers in other segments are built with them, so add new entry points at the end of the list.
A segment can have at most 127 functions (FARCALL doubles the number in one byte).

## 3.6 The stack during a far call

High addresses first. R2 points at the first free byte, as in SCRT:

```
caller's R6, high      pushed by the SCALL into FARCALL
caller's R6, low
caller's return, high  the address after the inline word
caller's return, low
hi(MTBANKNO)           a constant
caller's bank          the old MTBANKNO       <- popped into R6 by the callee's SRET
FRET, high             popped into R6 by FARCALL's own SEP R5,
FRET, low              so gone before the callee starts
```

The trick is in the bank bytes. The callee's SRET pops them into R6, so FRET starts with
`R6.1 = hi(MTBANKNO)` and `R6.0 = the caller's bank`. FRET gets the bank and most of a pointer
to MTBANKNO from one pop, with no free register needed. Above them on the stack are the caller's
return, which FARCALL pushed, and the caller's R6, which the SCALL pushed. Once FRET has popped
the caller's return back into R6, the stack holds exactly what a plain SCALL leaves (the caller's
R6), so FRET finishes with a plain SRET.

## 3.7 FARCALL and FRET

**FARCALL**, entered by SCALL: P = 3, X = 2, IE = 1, R6 -> the inline word, D = the caller's D.
It lives in the core region and runs with interrupts on. `R := v` stands for the
four-instruction load of a 16-bit constant. Keep FARCALL, FBUILD, FABSENT, FBAD, FNONEW and
FNONE within one page so that their short
branches reach.

```
FARCALL PHI  RF                    ; keep D (SCRT convention)
        ; 1. the function table, with R5 borrowed as a pointer
        LDA  R6, PLO RF            ; RF.0 = segment; R6 -> the function byte
        ANI  80H, BNZ FBAD         ; segment 128 or above
        GLO  RF, PLO R5, LDI hi(SEGFT), PHI R5
        LDN  R5, BZ FABSENT        ; high byte 0: segment absent
        STR  R2                    ; M(R2) = that high byte (temporary)
        GLO  RF, ORI 80H, PLO R5   ; R5 -> the low byte
        LDN  R5, PLO R5
        LDN  R2, PHI R5            ; R5 -> the function table
        ; 2. the entry
        LDA  R5, PLO RF            ; RF.0 = the callee's bank
        LDA  R5, STR R2            ; M(R2) = n, the number of functions
        LDN  R6, SD                ; n - function
        BNF  FBAD, BZ FBAD         ; function >= n
        LDA  R6, SHL, STR R2       ; M(R2) = 2 * function; R6 = the caller's return
                                   ; (the last access to the caller's bank)
        GLO  R5, ADD, PLO R5, GHI R5, ADCI 0, PHI R5   ; R5 -> the entry
        LDN  R5, BZ FBAD           ; high byte 0: an empty slot
        ; 3. the frame
FBUILD  GHI  R6, STXD, GLO R6, STXD            ; the caller's return
        LDI  hi(MTBANKNO), STXD
        R6 := MTBANKNO, LDN R6, STXD           ; the caller's bank
        LDI  hi(FRET), STXD, LDI lo(FRET), STXD
        ; 4. the callee's bank, unless it is in common memory (0)
        GLO  RF, BZ F1
        STR  R6                                ; MTBANKNO first,
        SEX  R6, OUT BANKPORT, SEX R2          ; then the port (3.8)
F1      LDA  R5, PHI R6, LDN R5, PLO R6        ; R6 = the entry
        R5 := SRET                             ; give R5 back
        GHI  RF                                ; restore D
        SEP  R5                                ; R3 := the entry, R6 := FRET

FABSENT INC  R6                    ; R6 = the caller's return
        LDI  0, PLO RF             ; no bank change
        R5 := FNONEW               ; R5 -> a word holding FNONE's address
        BR   FBUILD

FNONEW  DW   FNONE
FNONE   SEP  R5                    ; SRET -> FRET -> the caller, at once

FBAD    R5 := SRET                 ; give R5 back first: FTRAP's loop can be switched out
        LBR  FTRAP
```

`STR R2` writes the free byte at M(R2) as a temporary. That is safe with interrupts on, because
every interrupt handler starts with `DEC R2` (2.3).

**An absent segment is a NOP.** FARCALL builds the same frame and "calls" FNONE, which returns at
once. The caller gets back D and DF as it left them (nothing on that path touches DF), and
loses only RF.0. The CPT also returns silently from a missing segment.

**A bad call traps.** A segment number of 128 or more, a function number >= n, or an empty slot
in a present segment means the caller and the tables disagree, which is a build error. FTRAP
stores the call site (R6, which points at or just after the inline word) and RF.0 (the segment)
in common memory for a debugger, then does what MTTRAP does: saves the registers and loops
forever. FTRAP's loop is outside the core region, so the other tasks keep running, as on the
CPT. To stop the whole machine instead, turn interrupts off and use `IDL`.

**FRET**, entered by the callee's SRET: P = 3, R6 = hi(MTBANKNO) and the caller's bank.

```
FRET    PHI  RF                    ; keep the callee's D
        GLO  R6, PLO RF            ; RF.0 = the caller's bank
        LDI  lo(MTBANKNO), PLO R6  ; R6 -> MTBANKNO (R6.1 came from the stack)
        GLO  RF, STR R6            ; the variable first,
        SEX  R6, OUT BANKPORT      ; then the port
        SEX  R2
        INC  R2, LDXA, PLO R6, LDX, PHI R6     ; R6 = the caller's return (SCRT pop)
        GHI  RF                    ; D = the callee's result
        SEP  R5                    ; SRET: R3 := the caller's return, R6 := the caller's R6
```

`OUT` increments R(X), so `SEX R6, OUT` in FARCALL and FRET leaves R6 one past MTBANKNO. Both
reload R6 straight afterwards, so this is harmless, but keep it in mind when changing either.

FRET always restores the caller's bank, even after an absent-segment NOP, where the bank never
changed. It doesn't touch DF, so a callee can return a flag in DF.

FRET is in the core region too, so it is never switched out partway, and it runs with
interrupts on.

Nesting and recursion need nothing extra. Each far call keeps its own caller's bank on the stack,
and a callee can make far calls itself (its R6 = FRET is saved by the SCALL like any R6).

## 3.8 Banks and the Monitor

- **MTBANKNO** is the running task's current bank, as on the CPT. The switch saves it in the
  outgoing TCB, loads the incoming task's value, and writes it to the bank port. FARCALL, FRET,
  MTBANK and MTEXIT write it too.
- **R5 is never seen borrowed by another task.** FARCALL is in the core region (2.4), so the
  clock never switches a task out while R5 is away from SRET. SCALL and SRET (P = 4, 5) are never
  switched out either, so no frame needs R4 or R5 (2.5).
- **Interrupt handlers must not use SCALL or SRET.** An interrupt can land inside SCALL or SRET,
  where R4 or R5 is the running PC partway through its routine, or inside FARCALL, where R5 is
  borrowed. Write handlers with inline code, or with `SEP` to routines of their own.
- **Write the variable before the port** in MTBANK, which can be called from outside the core
  region. If a tick switches the task out between the two writes, the switch saves the new value,
  and on resume it writes the new value to the port. The task's own OUT then writes the same value
  again. Writing the port first would open a gap where the task resumes with the old bank mapped.
  FARCALL and FRET follow the same order, although being in the core region they don't need to.
- **Interrupt handlers** are in common memory and must not change the bank. A handler that needs
  data in a bank must save MTBANKNO, select the bank, and restore both before it returns.
- **Two start services.** An address and a seg.func number can't be told apart (0C00H is both),
  so they get separate jump-table slots:
  - **MTSTART** keeps the CPT form: R9 = an entry address, and the task starts in the caller's
    bank. Use it for tasks inside the caller's own segment.
  - **MTSTARTF** takes R9 = seg.func and resolves it through the same tables as FARCALL. The new
    task's initial bank is the segment's bank (saved in its TCB), and its R3 is the entry. An
    absent segment or a bad function traps, because a task that silently never starts would be
    hard to find. Give it a free slot in the jump table (004FH is unused on the CPT).

  Both build the same initial frame (2.6), and the task's final SRET goes to MTEXIT in common
  memory.
- **MTBANK** (select a bank, return the old one) stays as the way to reach data banks directly.
  Code that uses it must run in common memory, or in the bank it selects.

## 3.9 Cost

A far call runs about 110 instructions: the SCALL into FARCALL, FARCALL itself (about 65), the
callee's SRET, FRET and FRET's SRET. At 2 MHz (16 clocks per instruction) that is about 0.9 ms,
against about 0.2 ms for SCALL and SRET alone. Use SCALL within a segment, and group code so
that tight loops don't cross segments.

None of this adds interrupt latency. FARCALL, FRET, SCALL and SRET all run with interrupts on.

## 3.10 Serial receive: the latency budget

The UART receiver is the fastest interrupting device. The 1802 has one `/INT` line, so the UART
and the clock share it. The handler reads the UART's status first and the timer latch second.

**The budget.** A UART such as the CDP1854 holds one received character while it shifts in the
next. The handler has one character time to read it before it is overwritten (overrun). That
time must cover the longest stretch with interrupts off, plus the handler's own start:

| Baud (8N1, 10 bits) | Character time |
|---|---|
| 4800 | 2.08 ms |
| 9600 | 1.04 ms |
| 19200 | 0.52 ms |

**The longest stretch is the clock handler's own prologue.** Interrupts are off only inside the
interrupt handler, about 30 instructions before it returns or hands the switch to P = 0 (2.8),
and around the switch's 4-instruction stack load (2.5). Everything else, including FARCALL, the
core routines and the switch's saves and restores, runs with interrupts on.

| CPU clock | Worst case, interrupts off | Against 19200 baud (0.52 ms) |
|---|---|---|
| 4 MHz (the target) | about 0.13 ms | a fourfold margin |
| 2 MHz | about 0.25 ms | about half the budget spare |
| 1 MHz | about 0.5 ms | marginal |

**CPU load at 19200 baud.** A short receive handler (save D, DF and R7, check the UART, store the
byte in the ring, restore, `RET`) is about 25 instructions: about 0.1 ms at 4 MHz. Received
continuously, 19200 baud is 1920 characters a second, so receiving alone takes about 20% of the
CPU at 4 MHz (40% at 2 MHz). Transmitting by interrupt at the same time doubles that to about
40% (80% at 2 MHz). Bursts are fine. For sustained full-duplex traffic at 19200:

- send by polling from a task (fill the UART when it is ready, MTBREAK otherwise) rather than
  by a transmit interrupt, or
- keep the handlers as short as possible: no calls, the ring pointer kept in a fixed place, and
  one exit path, or
- run long transfers at a lower rate.

If you need more:

1. **Check the UART first** in the handler (2.8 does), so a waiting character is taken within a
   few instructions of the handler starting. The budget then only has to cover a handler that
   was already running when the character arrived.
2. **A faster CPU clock**, if the part allows it. Every time above scales with the clock.
3. **A UART with a FIFO** (a 16C550 has 16 bytes), which turns the budget from one character
   time into many.

**The receive handler** stores the character in a ring buffer in common memory and returns. It
doesn't switch tasks or use SCRT. A task reads the ring by polling with MTBREAK while it is
empty, as the CPT's keyboard task does with its ring.

## 3.11 Decisions

- **Bank hardware** (port, value written, window, number of banks): the target project's
  (2.12). Keep MTBANKNO as the record of the current bank even if the port can be read back.
- **SCRT** is the standard RCA one, which leaves R4 and R5 at their entry addresses after every
  use, as FARCALL's borrowing of R5 requires.
- **128 segments**, in one page of segment table (3.3).
- **An absent segment is a NOP. A bad call to a present segment traps** (3.7).
- **The fastest device is the UART receiver, at up to 19200 baud** (3.10). That fits the
  latency budget at clocks of about 1 MHz and up, with a fourfold margin at the target's 4 MHz.
- **CPU clock: 4 MHz** (target). Times in this document are at 2 MHz; halve them (2.1).
- **Tools: Asm/02 and Link/02.** The far call is an `.op` opcode (3.5). SEGTOOL generates
  FARDEFS, the function tables, the load list and the card image from SEGMENTS.DEF (3.14).
- **No DMA.** R0 is free for the switch to use as its PC (2.5). If DMA is ever added (a CDP1861,
  for example), the switch needs another reserved register, or must run as P = 1 with
  interrupts off.
- **Interrupts stay on, as on the 8080.** The clock handler doesn't switch a task unless P was 3
  and R3 is outside the core region (2.4). Interrupts are off only in the handler's prologue and
  around the switch's stack load.
- **Segments live on CompactFlash, in raw sectors** listed in a one-sector load list. Each
  carries its own function table, and the loader copies the table into common memory. Files are
  the upgrade path, through a file-system segment (3.13).

## 3.12 Open questions

1. Which 1802 part runs at 4 MHz (2.1): a CDP1802B/BC or a 1804/1805/1806.
2. Asm/02 and Link/02 details that SEGTOOL depends on (3.14, "To confirm").



## 3.13 Loading segments from CompactFlash

**The segment image.** Link/02 links each segment to a fixed address, so each segment needs its
place in the window decided at build time. Put it in SEGMENTS.DEF, for example
`segment 0Ch EDIT 8000h ED_INSERT ...`. The image starts with the function table, at that
address:

```
+0      bank byte (0 in the image; the loader fills in the copy)
+1      n, the number of functions
+2      n entry addresses
...     the segment's code and data
```

Several segments can share a bank if their address ranges in the window don't overlap. The
build checks that, or gives each segment a bank of its own.

**Raw sectors, not files.** Segment images sit in raw sectors on the card. There is no file
system, which keeps the loader small (common memory is shared by everything and cannot be
banked), the boot fast and predictable, and the loader free of anything that would itself need
loading. The cost is that the card is written by the build script, not by copying files from a
PC.

**The card layout:**

```
LBA 0           (left free: boot sector or partition table, if the card is ever shared)
LBA 1           the load list
LBA 2 ...       segment images, each in a fixed-size slot
```

**The load list** is one sector. Each entry gives a segment number, its page in the window, and
its length in sectors (the first LBA follows from the segment number, below). It carries a magic
number, a version and a checksum, so that the loader can reject a blank or damaged card. Absent
segments are not in it. SEGTOOL writes it; the exact format is in 3.14.

**Slots.** A slot is a fixed region of sectors reserved for one segment's image. The image is
written at the start of its slot and the rest is left unused, so a segment that grows is
rewritten in place without moving the others. Images packed end to end would instead force every
later image to move whenever one grew.

Every slot is the size of the window, the largest a segment can be: with an 8000H-FFFFH window,
32 KB or 64 sectors. A segment can then never outgrow its slot, and its slot follows from its
number:

```
first LBA of segment s = 2 + 64 * s
```

128 segments take 4 MB, which is small next to any CompactFlash card. The load list still
records each segment's length, so the loader reads only the sectors in use. (Scale 64 to the
window size if the target's window differs.)

The script writes a whole-card image for a new card, and can rewrite one slot plus the load list
to update a single segment.

**The loader**, for each segment in the list:

1. Choose a bank: the lowest-numbered bank (1 to NBANKS) in which the segment's pages are all
   free. Keep a map of which window pages are used in each bank, one bit per page, 16 bytes per
   bank for a 128-page window, in common memory. Mark the segment's pages used. If no bank has
   room, stop with an error. NBANKS comes from the target's bank hardware.
2. Select that bank and read the image from the CF card straight into the window. On the 1802,
   `INP` stores the byte it reads at M(R(X)) (and in D), so with X pointing into the window, the
   CF data register's bytes go to their place without a buffer. `INP` does not advance R(X), so
   follow each one with `INC`. The loader itself must be in common memory.
3. Copy the function table (2 + 2n bytes) from the start of the image to the next free place in
   the **function-table area**, and write the bank number into the copy's first byte. The area
   is a fixed block of common memory, `FTAREA` to `FTAREAEND`, filled from the bottom up. If a
   table doesn't fit, stop with an error. Size it from SEGMENTS.DEF: the sum of 2 + 2n over the
   present segments, at most 128 × 256 bytes in theory, and in practice a page or two.
4. Write the copy's address into the segment table: high byte at `SEGFT + s`, low byte at
   `SEGFT + 80H + s`.

Clear the segment table to zero before the first load, so that every segment not loaded is
absent. **Write the high byte last** (step 4). The high byte is what makes the segment present,
so a FARCALL never finds a half-written entry.

**When a listed segment can't be loaded** (card error, image not found, no free bank), the loader
should report it and stop. Leaving the segment absent would turn every call to it into a silent
NOP, which hides a broken installation. "Absent" should only ever mean "left out on purpose".

**When to load.** The simplest is at start-up, after MTPOOL and before the first task needs a
segment (2.13 step 4), so no task sees a segment appear. The loader can also run later as an
ordinary task, which lets the other tasks run while the card is read. It must then fill each
segment-table entry only after the segment's image and table are complete, which writing the
high byte last provides.

CF details (8-bit mode, 512-byte sectors, LBA addressing, status polling) belong to the target
project's CF driver. The loader only needs "read sectors s through s+k into bank b at p".

**The loader's interface.** Keep the common-memory part to one routine, LOADSEG: given a segment
number, a window address, a bank and a list of sector runs, it reads the image into the bank,
copies the function table and fills in the segment-table entry (steps 2-4 above). With raw
sectors the list has one run, taken from the load list. Everything else in the boot only
decides what to pass to LOADSEG.

### Later: segments as files

If segments should later be files (copied onto the card from a PC), add a file system without
changing common memory, in two stages:

1. **The raw loader loads one segment**, the file system, from a fixed raw slot, using LOADSEG.
2. **The file-system segment finds the rest.** Called with FCALL, it reads the directory and the
   FAT, and turns each segment's file name into a list of sector runs. It then calls LOADSEG
   with a plain SCALL (LOADSEG is in common memory, visible from every bank), and LOADSEG does
   the reads.

The file-system segment cannot read the images itself, because selecting the target bank would
unmap its own code. It only works out where the sectors are, and LOADSEG, in common memory,
moves the data. The same split applies to any file access from a banked segment: the
file-system segment finds the sectors, and a common-memory routine moves the bytes into the
caller's bank (3.2).

So the upgrade adds one segment and one raw slot for it. LOADSEG, FARCALL and the tables stay
as they are.

## 3.14 SEGTOOL: the segment build tool

SEGTOOL is a command-line tool that runs on the development machine, written in Python 3 with no
packages beyond the standard library. It turns one hand-written file, `SEGMENTS.DEF`, into
everything that must agree with it.

### Purpose

- Function numbers are defined in exactly one place.
- A published function number can never change by accident.
- Function tables, the load list and the card layout are never written by hand.

### Files

| File | Written by | Kept in version control |
|---|---|---|
| `SEGMENTS.DEF` | you | yes |
| `SEGMENTS.LOCK` | SEGTOOL (`gen`) | **yes**: it is the record of published numbers |
| `FARDEFS.INC` | SEGTOOL (`gen`) | no (generated) |
| `FT_<name>.ASM`, one per present segment | SEGTOOL (`gen`) | no (generated) |
| `<name>.BIN`, one per present segment | Link/02 | no (built) |
| `LOADLIST.BIN` (512 bytes) | SEGTOOL (`image`, `slot`) | no (built) |
| `CARD.IMG` | SEGTOOL (`image`) | no (built) |

### SEGMENTS.DEF

Plain text. `;` starts a comment that runs to the end of the line. Blank lines are ignored.
Names are case-insensitive and written out in upper case. Numbers are decimal, or hexadecimal
with an `h` suffix (`0Ch`), as in Asm/02.

```
; window   the address range of the bank window (one line, first)
window 8000h FFFFh

; segment  <number> <name> <address> <functions...>
segment 0Ch EDIT  8000h  ED_INSERT ED_DELETE ED_FIND
segment 12h FILER 8000h  FI_OPEN FI_CLOSE
               FI_READ FI_WRITE              ; a line starting with blanks continues the list
segment 13h PRINT C000h  PR_START - PR_STOP  ; "-" is a retired slot (3.3: an empty slot)

; absent   <number> <name> <functions...>    ; left out on purpose: calls are NOPs (3.7)
absent  20h SPELL        SP_CHECK SP_ADD
```

Rules, each one an error if broken:

- `window` comes first, once. Both addresses are page-aligned at the start, and the end is
  `xxFFh`.
- A segment number is 0-127 and used once. A segment name is used once.
- A segment's address is page-aligned (low byte 00h) and inside the window.
- A function name is unique across the whole file. A name is a letter or `_` followed by letters,
  digits and `_`. Check the maximum label length against Asm/02.
- A segment has 0-127 function slots, counting `-` slots.
- **A function's number is its position in its segment's list, from 0.** Add new functions at
  the end. To remove one, replace its name with `-`, which keeps the positions of the rest.

An `absent` segment still lists its functions, so that callers can be built with their equates
before the segment exists. It gets no function table and is not loaded.

### Commands

```
segtool gen   [-d SEGMENTS.DEF] [-o DIR]
segtool image [-d SEGMENTS.DEF] [-b BINDIR] [-o CARD.IMG]
segtool slot  [-d SEGMENTS.DEF] [-b BINDIR] NAME
segtool list  [-d SEGMENTS.DEF]
```

Exit status 0 on success, 1 on any error. Errors and warnings go to standard error as
`SEGMENTS.DEF:<line>: <message>`, or `<file>: <message>` for binaries.

**`gen`** runs before assembly. It checks the rules above, checks the lock (below), and writes
FARDEFS.INC and the FT files into DIR (default: the current directory). It rewrites a file only
if its contents change, so `make` doesn't rebuild needlessly.

**`image`** runs after Link/02 has built every present segment's `<name>.BIN`. It checks each
binary (below), then writes LOADLIST.BIN and CARD.IMG.

**`slot NAME`** is for updating one segment on an existing card. It checks that segment's
binary, writes `<name>.SLOT` (the binary padded to whole sectors) and LOADLIST.BIN, and prints
the sector at which to write each. The load list holds every segment's length, so `slot` reads
every present segment's `<name>.BIN` in BINDIR, as `image` does, and fails if one is missing.
For example:

```
EDIT.SLOT     -> sector 770 (2 + 64 * 0Ch), 23 sectors
LOADLIST.BIN  -> sector 1
```

**`list`** prints every segment and function with its number. It writes nothing, and is useful
for checking a call site by hand.

### The lock

`SEGMENTS.LOCK` records every function name that has ever been given a number, one per line:

```
ED_INSERT 0C00h
ED_DELETE 0C01h
```

`gen` compares SEGMENTS.DEF with the lock:

- A name in both with **the same number**: fine.
- A name in both with **a different number**: error. This is the mistake the lock exists to
  catch: an insertion in the middle of a list, or a segment renumbered.
- A name in the lock but **missing from SEGMENTS.DEF**: error. Retire it with `-` instead, so
  that later positions stay put.
- A name **only in SEGMENTS.DEF**: new. `gen` adds it to the lock.
- A `-` slot whose position is in the lock under some name: fine (that function was retired).

`gen --force` accepts changed numbers and rewrites the lock to match. It is for before anything
has been published, or after every segment and caller has been rebuilt.

### FARDEFS.INC

```
; FARDEFS.INC: generated by SEGTOOL from SEGMENTS.DEF. Do not edit.
.op "FCALL","W","D4 00 46 W1"     ; SEP R4, DW 0046H, DW fn (3.5)

SEG_EDIT:   equ  0Ch
ED_INSERT:  equ  0C00h            ; EDIT.0
ED_DELETE:  equ  0C01h            ; EDIT.1
ED_FIND:    equ  0C02h            ; EDIT.2
...
SEG_SPELL:  equ  20h              ; absent
SP_CHECK:   equ  2000h            ; SPELL.0
```

One `SEG_<name>` per segment, absent ones included, and one equate per function, in segment
order and then function order. Retired slots get no equate. Including the `.op` line here means
every caller gets the FCALL opcode from the same include.

### FT_<name>.ASM

One per present segment. It must be the first object linked into the segment, so that the table
is at the segment's address.

```
; FT_EDIT.ASM: generated by SEGTOOL from SEGMENTS.DEF. Do not edit.
            org    8000h
            extrn  ED_INSERT_E
            extrn  ED_DELETE_E
            extrn  ED_FIND_E
FT_EDIT:    db     0              ; bank: filled in by the loader (3.13)
            db     3              ; number of function slots
            dw     ED_INSERT_E    ; EDIT.0
            dw     ED_DELETE_E    ; EDIT.1
            dw     ED_FIND_E      ; EDIT.2
```

A retired slot is `dw 0`, which FARCALL treats as an empty slot and traps on (3.7).

The segment's own source marks each entry point with `<function>_E` and declares it `public`.
If one is missing or misspelled, Link/02 reports an unresolved external, so code and list
cannot drift apart unnoticed.

### Checks on each binary (`image`, `slot`)

For each present segment, `<name>.BIN` in BINDIR must:

1. exist;
2. start at the segment's address (see "To confirm");
3. begin with the function table: byte 0 is 0 and byte 1 is the segment's number of slots.
   This catches an FT file that wasn't linked first;
4. fit between the segment's address and the window's end, which also guarantees it fits its
   64-sector slot.

Each entry address in the table (bytes 2 onwards) must lie inside the segment's own range, or be
0 for a retired slot. This catches a `_E` label that resolved to the wrong place.

**Overlap warning.** If two present segments' ranges overlap, SEGTOOL warns. That is allowed, but
the loader cannot put them in the same bank (3.13), so they need two banks.

### LOADLIST.BIN (the load list sector, LBA 1)

512 bytes, all multi-byte values big-endian:

```
+0      4 bytes   "SEGL"
+4      1 byte    format version, 1
+5      1 byte    number of entries, k (at most 128)
+6      3 bytes   entry 0: segment number, window page (address high byte), length in sectors
+9      3 bytes   entry 1
...               k entries, in segment-number order
...               zero up to +509
+510    2 bytes   checksum: the 16-bit sum of bytes 0-509
```

The length in sectors is the binary's size rounded up to whole 512-byte sectors (1-64). The
loader rejects the card if the magic, version or checksum is wrong (3.13).

### CARD.IMG

A raw image to write to the card from sector 0, for example with `dd`:

```
sector 0                  zeros
sector 1                  LOADLIST.BIN
sector 2 + 64 * s         segment s's binary, padded with zeros to whole sectors
everything else           zeros
```

Its size is 2 + 64 × (highest present segment number + 1) sectors, at most about 4 MB. Writing
it to a card replaces everything in those sectors.

### Build order

```
segtool gen                         ; FARDEFS.INC, FT_*.ASM; updates SEGMENTS.LOCK
asm02 / link02, each segment        ; FT_<name> first, then its code -> <name>.BIN
segtool image                       ; checks; LOADLIST.BIN, CARD.IMG
```

A makefile drives this: every segment's sources depend on FARDEFS.INC, which depends on
SEGMENTS.DEF.

### To confirm against Asm/02 and Link/02

SEGTOOL depends on these, and each should be checked once with a small test:

1. **`.op` with a `W` argument** emits the high byte first, and accepts a symbol defined by
   `equ` (3.5).
2. **The equate syntax** `NAME: equ value`, and the maximum label length.
3. **`extrn` plus `dw`** of an external label in the FT file is resolved by Link/02 into the
   absolute address.
4. **Link order:** the first object named to Link/02 is placed first, at its `org`.
5. **Binary output (`-b`)** starts at the lowest address linked, not at 0000H. If it starts at
   0000H, SEGTOOL must skip the leading padding up to the segment's address. Make that a setting
   in SEGTOOL rather than guessing.