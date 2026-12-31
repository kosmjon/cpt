//! mol80asm — assembler/transpiler for CPT Corporation's MOL80.
//!
//! This early milestone implements the front end: a column-aware lexer and a recursive-descent
//! parser producing an AST for the confirmed subset of the MOL80 grammar. Code generation, the
//! ISA table, label resolution, and output emitters are future work tracked in the spec.

pub mod ast;
pub mod codegen;
pub mod diag;
pub mod emit;
pub mod isa;
pub mod lexer;
pub mod parser;
pub mod symbols;
pub mod token;

use ast::Program;
use codegen::Assembly;
use diag::Diagnostics;
use lexer::Lexer;
use parser::Parser;

pub use codegen::Relocation;

/// Result of a front-end run: the parsed program and any diagnostics collected.
pub struct ParseOutput {
    pub program: Program,
    pub diags: Diagnostics,
}

/// Lex and parse MOL80 source into an AST, collecting diagnostics (never panics on bad input).
pub fn parse_source(file: &str, src: &str) -> ParseOutput {
    let mut diags = Diagnostics::new(file);
    let tokens = Lexer::new(&mut diags).tokenize(src);
    let program = Parser::new(tokens, &mut diags).parse_program();
    ParseOutput { program, diags }
}

/// Result of a full assembly: the emitted bytes (if successful) and diagnostics.
pub struct AssembleOutput {
    pub assembly: Option<Assembly>,
    pub diags: Diagnostics,
}

/// Lex, parse, and assemble MOL80 source into 8080 bytes.
pub fn assemble_source(file: &str, src: &str) -> AssembleOutput {
    let mut diags = Diagnostics::new(file);
    let tokens = Lexer::new(&mut diags).tokenize(src);
    let program = Parser::new(tokens, &mut diags).parse_program();
    let assembly = if diags.has_errors() {
        None
    } else {
        codegen::assemble(&program, &mut diags)
    };
    AssembleOutput { assembly, diags }
}

/// Result of a multi-file assembly: the image (if successful) and each file's diagnostics,
/// followed by the link step's (named `<link>`).
pub struct MultiAssembleOutput {
    pub assembly: Option<Assembly>,
    pub diags: Vec<Diagnostics>,
}

/// Assemble several files into one image, in the order given. Equates (`NAME==value`,
/// `NAME EQU value`) are shared by all files, so a file of equates can be listed first like
/// an include. Labels are local to their file (its name, without directory or extension, is
/// the scope); files reach each other through `ENTRY('name')` and `CALL('name')`.
pub fn assemble_files(files: &[(String, String)]) -> MultiAssembleOutput {
    let mut all = Vec::new();
    // Pass 1: the equates of every file.
    let mut equates = std::collections::HashMap::new();
    for (name, src) in files {
        let mut d = Diagnostics::new(name);
        let mut lx = Lexer::new(&mut d).with_equates(equates.clone());
        lx.collect(src);
        equates = lx.equates().clone();
        all.push(d);
    }
    // Pass 2: tokenize and parse each file with all of them.
    let mut programs = Vec::new();
    for (i, (_, src)) in files.iter().enumerate() {
        let tokens = Lexer::new(&mut all[i]).with_equates(equates.clone()).tokenize_collected(src);
        programs.push(Parser::new(tokens, &mut all[i]).parse_program());
    }
    let mut link = Diagnostics::new("<link>");
    let assembly = if all.iter().any(|d| d.has_errors()) {
        None
    } else {
        let scopes: Vec<String> = files
            .iter()
            .map(|(name, _)| {
                std::path::Path::new(name)
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| name.clone())
            })
            .collect();
        let modules: Vec<(&str, &Program)> =
            scopes.iter().map(String::as_str).zip(programs.iter()).collect();
        codegen::assemble_modules(&modules, &mut link)
    };
    all.push(link);
    MultiAssembleOutput { assembly, diags: all }
}

/// Result of transpilation: standard 8080 assembly text (if parsing succeeded) + diagnostics.
pub struct TranspileOutput {
    pub asm: Option<String>,
    pub diags: Diagnostics,
}

/// Lex, parse, and transpile MOL80 source to standard Intel 8080 assembly text.
pub fn transpile_source(file: &str, src: &str) -> TranspileOutput {
    let mut diags = Diagnostics::new(file);
    let tokens = Lexer::new(&mut diags).tokenize(src);
    let program = Parser::new(tokens, &mut diags).parse_program();
    let asm = if diags.has_errors() {
        None
    } else {
        Some(emit::transpile(&program))
    };
    TranspileOutput { asm, diags }
}

/// Convenience: just the token stream (used by tests and the `--tokens` CLI mode).
pub fn tokenize_source(file: &str, src: &str) -> (Vec<token::Token>, Diagnostics) {
    let mut diags = Diagnostics::new(file);
    let tokens = Lexer::new(&mut diags).tokenize(src);
    (tokens, diags)
}
