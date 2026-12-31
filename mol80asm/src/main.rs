//! mol80asm command line.
//!
//! ```text
//! mol80asm [options] file...
//!   file            a MOL source file, or a .obj object file (compiled earlier with --obj)
//!   --link <file>   link script (placement of modules and locations; see link.rs)
//!   --lib <file>    source library with /FILE sections, for FILE('name') (repeatable)
//!   --cond NAME=v   set a conditional-compilation condition (default [8000]=1)
//!   --list <file>   write the compilation listings ("-" for standard output)
//!   --obj <dir>     write each compiled module as <dir>/<file stem>.obj; do not link
//!   --bin <file>    write the linked image, from its lowest address
//!   --compare <f>   compare every linked byte with a memory image (offset = address)
//!   --entries       list the external names and their addresses
//!   --map           list where each module and location was placed
//!   --asm <file>    write the linked program as Intel 8080 assembly ("-" for standard output)
//! Without --bin, --compare, --obj, --entries, --map or --asm, a hex dump of the image is
//! printed.
//! ```

use mol80asm::{link, module, object, source, Options};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("mol80asm: {}", e);
            ExitCode::from(2)
        }
    }
}

fn read(p: &str) -> Result<String, String> {
    std::fs::read_to_string(p).map_err(|e| format!("cannot read {}: {}", p, e))
}

fn run() -> Result<bool, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut files = Vec::new();
    let mut script = None;
    let mut opts = Options::default();
    let mut list = None;
    let mut objdir = None;
    let mut bin = None;
    let mut compare = None;
    let mut entries = false;
    let mut map = false;
    let mut asm: Option<String> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| format!("{} needs a value", a));
        match a.as_str() {
            "--link" => script = Some(read(&val()?)?),
            "--lib" => {
                let p = val()?;
                opts.library.add_text(&read(&p)?).map_err(|e| format!("{}: {}", p, e))?;
            }
            "--cond" => {
                let v = val()?;
                let (k, x) = v.split_once('=').ok_or("--cond NAME=value")?;
                opts.conditions.insert(k.trim_matches(['[', ']']).to_string(), x.parse().map_err(|_| "--cond NAME=number")?);
            }
            "--list" => list = Some(val()?),
            "--obj" => objdir = Some(val()?),
            "--bin" => bin = Some(val()?),
            "--compare" => compare = Some(val()?),
            "--entries" => entries = true,
            "--map" => map = true,
            "--asm" => asm = Some(val()?),
            s if s.starts_with("--") => return Err(format!("unknown option {}", s)),
            s => files.push(s.to_string()),
        }
    }
    if files.is_empty() {
        return Err("usage: mol80asm [--link f] [--lib f] [--cond N=v] [--list f] [--obj dir] [--bin f] [--compare f] [--entries] [--map] file...".into());
    }
    let mut mods = Vec::new();
    for f in &files {
        let text = read(f)?;
        if f.to_ascii_lowercase().ends_with(".obj") {
            mods.push(object::from_text(f, &text)?);
        } else {
            mods.push(module::compile(f, &text, &opts));
        }
    }
    let mut ok = true;
    for m in &mods {
        for msg in &m.msgs {
            let kind = if msg.warning { "warning" } else { "error" };
            eprintln!("{}:{}: {}: {}", m.file, msg.line, kind, msg.text);
            ok &= msg.warning;
        }
    }
    if let Some(l) = &list {
        let text: String = mods.iter().filter(|m| !m.listing.is_empty()).map(module::render_listing).collect::<Vec<_>>().join("\x0c\n");
        if l == "-" {
            print!("{}", text);
        } else {
            std::fs::write(l, text).map_err(|e| format!("cannot write {}: {}", l, e))?;
        }
    }
    if let Some(dir) = &objdir {
        if !ok {
            return Ok(false);
        }
        for (m, f) in mods.iter().zip(&files) {
            let stem = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
            let p = std::path::Path::new(dir).join(format!("{}.obj", stem));
            std::fs::write(&p, object::to_text(m)).map_err(|e| format!("cannot write {}: {}", p.display(), e))?;
        }
        return Ok(true);
    }
    if !ok {
        return Ok(false);
    }
    if list.is_some() && bin.is_none() && compare.is_none() && !entries && !map && asm.is_none() {
        return Ok(true); // listings only: no link
    }
    let sc = match &script {
        Some(s) => link::Script::parse(s)?,
        None => link::Script::default(),
    };
    let img = match link::link(&mods, &sc) {
        Ok(i) => i,
        Err(es) => {
            for e in es {
                eprintln!("link: error: {}", e);
            }
            return Ok(false);
        }
    };
    if map {
        for (t, a, n) in &img.modules {
            println!("{:04X}H {:5} bytes  module '{}'", a, n, t);
        }
        for (t, a, n) in &img.locations {
            println!("{:04X}H {:5} bytes  location '{}'", a, n, t);
        }
    }
    if entries {
        for (n, a) in &img.entries {
            println!("{:04X}  '{}'", a, n);
        }
    }
    if let Some(p) = &bin {
        std::fs::write(p, &img.bytes).map_err(|e| format!("cannot write {}: {}", p, e))?;
        eprintln!(
            "wrote {} bytes ({:04X}H-{:04X}H) to {}",
            img.bytes.len(),
            img.origin,
            img.origin as usize + img.bytes.len().saturating_sub(1),
            p
        );
    }
    if let Some(p) = &compare {
        let image = std::fs::read(p).map_err(|e| format!("cannot read {}: {}", p, e))?;
        let mut checked = 0;
        let mut differ = 0;
        for (i, (&b, &e)) in img.bytes.iter().zip(&img.emitted).enumerate() {
            if !e {
                continue;
            }
            let a = img.origin as usize + i;
            checked += 1;
            match image.get(a) {
                Some(&m) if m == b => {}
                m => {
                    differ += 1;
                    if differ <= 40 {
                        match m {
                            Some(m) => println!("{:04X}: assembled {:02X}, image {:02X}", a, b, m),
                            None => println!("{:04X}: assembled {:02X}, past the end of the image", a, b),
                        }
                    }
                }
            }
        }
        println!("{} bytes compared with {}: {} differ", checked, p, differ);
        ok &= differ == 0;
    }
    if let Some(p) = &asm {
        let text = mol80asm::asm::transpile(&mods, &img);
        if p == "-" {
            print!("{}", text);
        } else {
            std::fs::write(p, text).map_err(|e| format!("cannot write {}: {}", p, e))?;
        }
    }
    if bin.is_none() && compare.is_none() && !entries && !map && list.is_none() && asm.is_none() {
        for (k, chunk) in img.bytes.chunks(16).enumerate() {
            let hex: Vec<String> = chunk.iter().map(|b| format!("{:02X}", b)).collect();
            println!("{:04X}:  {}", img.origin as usize + k * 16, hex.join(" "));
        }
        println!("({} bytes)", img.bytes.len());
    }
    let _ = source::default_conditions;
    Ok(ok)
}
