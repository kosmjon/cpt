# MOL80 Assembler — Implementation Plan

The assembler was rebuilt to the 1980 manual (the earlier, pre-manual implementation is in the
git history before this change).

- [x] 1. Transcribe the manual (`manual/`, proofread).
- [x] 2. Requirements from the manual (`requirements.md`), gap analysis (`gap-analysis.md`),
      decisions on the open questions (end of `requirements.md`).
- [x] 3. Rebuild `mol80asm` (see `design.md`)
  - [x] 3.1 Source layer: `;` rules, labels, comment lines, equates and substitution, FILE
        library, conditional compilation.
  - [x] 3.2 Statement syntax and basic instructions.
  - [x] 3.3 Macro families: register-pair transfers, work registers, chaining, immediates and
        pointers, word macros, indexed forms, stack, shifts and divides, increments,
        multiply, sign inversion, three-register and pair arithmetic, HL chains.
  - [x] 3.4 Program flow: all flag-test spellings, comparisons, compound conditionals,
        loop-end transformation, indexed jump, `/BC` `/DE`.
  - [x] 3.5 Module structure: locations, data, entries, TITLE, OPTION, END, errors E101-E122,
        listing.
  - [x] 3.6 Relocatable objects, linker and link scripts; `--asm` transpilation.
  - [x] 3.7 Tests: all appendix rows, the listing page, the chapters' examples.
- [x] 4. Convert the existing sources (`cpm/`, `monitor/`, `speaker/`, `mt/`,
      `mol80asm/examples/`) with identical bytes; `mt/` still matches the CPT disk.
- [ ] 5. Open
  - [ ] 5.1 Column numbers in messages (TOOL-3 criterion 1).
  - [ ] 5.2 OPTION(TRACE) (calls 'MT TRACE' at external entry points; obsolescent in the
        manual) is accepted and ignored.
  - [ ] 5.3 Encodings as a data table (TOOL-4 criterion 1), if wanted.
