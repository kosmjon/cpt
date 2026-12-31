//! CLI entry point for mol80asm.
//!
//! Usage:
//!   mol80asm <file.mol>              Assemble and print a hex listing of the output bytes.
//!   mol80asm --tokens <file.mol>     Print the token stream.
//!   mol80asm --ast <file.mol>        Print the parsed AST.
//!   mol80asm --bin <out> <file.mol>  Assemble and write a raw binary image to <out>.
//!
//! Diagnostics are reported with file/line/column; a non-zero exit code indicates errors and
//! no binary is written on failure (Req 6.4).

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let result = match args.as_slice() {
        [flag, path] if flag == "--tokens" => run_tokens(path),
        [flag, path] if flag == "--ast" => run_ast(path),
        [flag, path] if flag == "--asm" => run_asm(path),
        [flag, path] if flag == "--reloc" => run_reloc(path),
        [flag, out, path] if flag == "--bin" => run_bin(path, out),
        [path] if !path.starts_with("--") => run_listing(path),
        _ => match run_multi(&args) {
            Some(r) => r,
            None => {
                eprintln!("usage: mol80asm [--tokens|--ast|--asm|--reloc|--bin <out>] <file.mol>");
                eprintln!("       mol80asm [--bin <out>] [--compare <image>] [--entries] <file.mol>...");
                return ExitCode::from(2);
            }
        },
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(()) => ExitCode::FAILURE,
    }
}

fn read(path: &str) -> Result<String, ()> {
    std::fs::read_to_string(path).map_err(|e| {
        eprintln!("error: cannot read {}: {}", path, e);
    })
}

fn run_tokens(path: &str) -> Result<(), ()> {
    let src = read(path)?;
    let (tokens, diags) = mol80asm::tokenize_source(path, &src);
    for t in &tokens {
        println!("{}:{}  {:?}", t.span.line, t.span.col, t.kind);
    }
    report(&diags)
}

fn run_ast(path: &str) -> Result<(), ()> {
    let src = read(path)?;
    let out = mol80asm::parse_source(path, &src);
    for line in &out.program.lines {
        println!("{:?}", line);
    }
    report(&out.diags)
}

fn run_asm(path: &str) -> Result<(), ()> {
    let src = read(path)?;
    let out = mol80asm::transpile_source(path, &src);
    if let Some(asm) = &out.asm {
        print!("{}", asm);
    }
    report(&out.diags)
}

fn run_reloc(path: &str) -> Result<(), ()> {
    let src = read(path)?;
    let out = mol80asm::assemble_source(path, &src);
    if let Some(asm) = &out.assembly {
        println!("origin: {:04X}H   {} byte(s)   {} relocation(s)", asm.origin, asm.bytes.len(), asm.relocations.len());
        println!("OFFSET  WIDTH  SYMBOL");
        for r in &asm.relocations {
            println!("{:04X}    {:>5}  {}", r.offset, r.width, r.symbol);
        }
    }
    report(&out.diags)
}

fn run_listing(path: &str) -> Result<(), ()> {
    let src = read(path)?;
    let out = mol80asm::assemble_source(path, &src);
    if let Some(asm) = &out.assembly {
        print_hex(asm.origin, &asm.bytes);
    }
    report(&out.diags)
}

fn run_bin(path: &str, out_path: &str) -> Result<(), ()> {
    let src = read(path)?;
    let out = mol80asm::assemble_source(path, &src);
    match &out.assembly {
        Some(asm) => {
            if let Err(e) = std::fs::write(out_path, &asm.bytes) {
                eprintln!("error: cannot write {}: {}", out_path, e);
                return Err(());
            }
            eprintln!("wrote {} bytes to {}", asm.bytes.len(), out_path);
            report(&out.diags)
        }
        None => {
            // Assembly failed: report and write nothing (Req 6.4).
            let _ = report(&out.diags);
            Err(())
        }
    }
}

/// Several files assembled into one image (labels local to each file, equates shared):
///   --bin <out>        write the image (from its lowest address) to <out>
///   --compare <image>  check every assembled byte against a memory image (a file whose
///                      offset n holds address n, e.g. a `cpt-run --cpt-boot` dump)
///   --entries          list the external entry points and their addresses
/// Without --bin or --compare, prints the hex listing. Returns None on bad arguments.
fn run_multi(args: &[String]) -> Option<Result<(), ()>> {
    let mut bin: Option<String> = None;
    let mut compare: Option<String> = None;
    let mut entries = false;
    let mut files = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--bin" => bin = Some(it.next()?.clone()),
            "--compare" => compare = Some(it.next()?.clone()),
            "--entries" => entries = true,
            s if s.starts_with("--") => return None,
            s => files.push(s.to_string()),
        }
    }
    if files.is_empty() {
        return None;
    }
    let mut sources = Vec::new();
    for f in &files {
        match read(f) {
            Ok(s) => sources.push((f.clone(), s)),
            Err(()) => return Some(Err(())),
        }
    }
    let out = mol80asm::assemble_files(&sources);
    let mut ok = true;
    for d in &out.diags {
        ok &= report(d).is_ok();
    }
    let Some(asm) = out.assembly else { return Some(Err(())) };
    if entries {
        for (name, addr) in &asm.entries {
            println!("{:04X}  {}", addr, name);
        }
    }
    if let Some(path) = &bin {
        if let Err(e) = std::fs::write(path, &asm.bytes) {
            eprintln!("error: cannot write {}: {}", path, e);
            return Some(Err(()));
        }
        eprintln!("wrote {} bytes ({:04X}H-{:04X}H) to {}", asm.bytes.len(), asm.origin,
            asm.origin as usize + asm.bytes.len().saturating_sub(1), path);
    }
    if let Some(path) = &compare {
        let image = match std::fs::read(path) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("error: cannot read {}: {}", path, e);
                return Some(Err(()));
            }
        };
        let mut checked = 0usize;
        let mut differ = 0usize;
        for (i, (&b, &real)) in asm.bytes.iter().zip(&asm.emitted).enumerate() {
            if !real {
                continue;
            }
            let addr = asm.origin as usize + i;
            checked += 1;
            match image.get(addr) {
                Some(&m) if m == b => {}
                m => {
                    differ += 1;
                    if differ <= 40 {
                        match m {
                            Some(m) => println!("{:04X}: assembled {:02X}, image {:02X}", addr, b, m),
                            None => println!("{:04X}: assembled {:02X}, past the end of the image", addr, b),
                        }
                    }
                }
            }
        }
        println!("{} bytes compared with {}: {} differ", checked, path, differ);
        ok &= differ == 0;
    }
    if bin.is_none() && compare.is_none() && !entries {
        print_hex(asm.origin, &asm.bytes);
    }
    Some(if ok { Ok(()) } else { Err(()) })
}

/// Print a simple address + hex-byte listing.
fn print_hex(origin: u16, bytes: &[u8]) {
    for (i, chunk) in bytes.chunks(16).enumerate() {
        let addr = origin as usize + i * 16;
        let hex: Vec<String> = chunk.iter().map(|b| format!("{:02X}", b)).collect();
        println!("{:04X}:  {}", addr, hex.join(" "));
    }
    println!("({} bytes)", bytes.len());
}

fn report(diags: &mol80asm::diag::Diagnostics) -> Result<(), ()> {
    if !diags.is_empty() {
        eprint!("{}", diags.render());
        eprintln!("{} diagnostic(s)", diags.len());
    }
    if diags.has_errors() {
        Err(())
    } else {
        Ok(())
    }
}
