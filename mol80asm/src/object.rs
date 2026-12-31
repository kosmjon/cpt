//! The relocatable object file: a "decimal object program" (manual pp. 14, 19-20) holding
//! the module's locations, its EXTERNAL ADDRESSES, its labels as (location, offset) pairs,
//! the main location's code in decimal and the references still to be resolved.
//!
//! The manual names these parts but not their layout (decision Q6), so the layout is ours:
//!
//! ```text
//! TITLE 'MT CORE'
//! LOCATION 0 MAIN 1244 1
//! LOCATION 1 'MT TIMER' 6 1
//! LOCATION 2 WORK 10 1
//! LOCATION 3 DUMMY 8 256
//! ENTRY 'MTBREAK' 456
//! INTERRUPT 2 45
//! LABEL MTLOOP 0 123
//! CODE 0 205 0 0 58 ...
//! FIXUP 1 2 0 +'MTWAIT'
//! FIXUP 4 2 3 +MTLOOP -BASE
//! END
//! ```

use crate::module::{Fixup, LocDef, LocKind, Module};
use crate::syntax::{Sym, Val};

pub fn to_text(m: &Module) -> String {
    let mut s = String::new();
    s.push_str(&format!("TITLE '{}'\n", m.title));
    for (i, l) in m.locations.iter().enumerate() {
        let name = match &l.kind {
            LocKind::Main => "MAIN".to_string(),
            LocKind::Work => "WORK".to_string(),
            LocKind::Dummy => "DUMMY".to_string(),
            LocKind::Named(n) => format!("'{}'", n),
        };
        s.push_str(&format!("LOCATION {} {} {} {}\n", i, name, l.size, l.align));
    }
    for (n, off) in &m.entries {
        s.push_str(&format!("ENTRY '{}' {}\n", n, off));
    }
    for (n, off) in &m.interrupts {
        s.push_str(&format!("INTERRUPT {} {}\n", n, off));
    }
    for (n, (loc, off)) in &m.labels {
        s.push_str(&format!("LABEL {} {} {}\n", n, loc, off));
    }
    for (k, chunk) in m.code.chunks(16).enumerate() {
        let v: Vec<String> = chunk.iter().map(|b| b.to_string()).collect();
        s.push_str(&format!("CODE {} {}\n", k * 16, v.join(" ")));
    }
    for f in &m.fixups {
        let mut t = format!("FIXUP {} {} {}", f.at, f.width, f.val.k);
        for (c, sym) in &f.val.syms {
            let sign = if *c < 0 { "-" } else { "+" };
            for _ in 0..c.abs() {
                match sym {
                    Sym::Label(n) => t.push_str(&format!(" {}{}", sign, n)),
                    Sym::Ext(n) => t.push_str(&format!(" {}'{}'", sign, n)),
                }
            }
        }
        s.push_str(&t);
        s.push('\n');
    }
    s.push_str("END\n");
    s
}

pub fn from_text(file: &str, text: &str) -> Result<Module, String> {
    let mut m = Module { file: file.to_string(), ..Default::default() };
    let err = |i: usize, e: &str| format!("{}:{}: {}", file, i + 1, e);
    for (i, line) in text.lines().enumerate() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        let (kw, rest) = l.split_once(' ').unwrap_or((l, ""));
        let num = |s: &str| s.parse::<i64>().map_err(|_| err(i, &format!("bad number {}", s)));
        match kw {
            "TITLE" => m.title = rest.trim().trim_matches('\'').to_string(),
            "LOCATION" => {
                let r = rest.trim();
                let (n, r) = r.split_once(' ').ok_or_else(|| err(i, "bad LOCATION"))?;
                let _ = num(n)?;
                let (kind, r) = if let Some(q) = r.strip_prefix('\'') {
                    let end = q.find('\'').ok_or_else(|| err(i, "bad name"))?;
                    (LocKind::Named(q[..end].to_string()), q[end + 1..].trim())
                } else {
                    let (k, r) = r.split_once(' ').ok_or_else(|| err(i, "bad LOCATION"))?;
                    let kind = match k {
                        "MAIN" => LocKind::Main,
                        "WORK" => LocKind::Work,
                        "DUMMY" => LocKind::Dummy,
                        _ => return Err(err(i, "bad location kind")),
                    };
                    (kind, r)
                };
                let mut p = r.split_whitespace();
                let size = num(p.next().unwrap_or(""))? as u32;
                let align = num(p.next().unwrap_or(""))? as u32;
                m.locations.push(LocDef { kind, size, align });
            }
            "ENTRY" => {
                let r = rest.trim().strip_prefix('\'').ok_or_else(|| err(i, "bad ENTRY"))?;
                let end = r.find('\'').ok_or_else(|| err(i, "bad ENTRY"))?;
                m.entries.push((r[..end].to_string(), num(r[end + 1..].trim())? as u32));
            }
            "INTERRUPT" => {
                let mut p = rest.split_whitespace();
                let n = num(p.next().unwrap_or(""))? as u8;
                let off = num(p.next().unwrap_or(""))? as u32;
                m.interrupts.push((n, off));
            }
            "LABEL" => {
                let mut p = rest.split_whitespace();
                let n = p.next().ok_or_else(|| err(i, "bad LABEL"))?.to_string();
                let loc = num(p.next().unwrap_or(""))? as usize;
                let off = num(p.next().unwrap_or(""))? as u32;
                m.labels.insert(n, (loc, off));
            }
            "CODE" => {
                let mut p = rest.split_whitespace();
                let at = num(p.next().unwrap_or(""))? as usize;
                if m.code.len() != at {
                    return Err(err(i, "CODE lines out of order"));
                }
                for b in p {
                    m.code.push(num(b)? as u8);
                }
            }
            "FIXUP" => {
                let mut p = rest.split_whitespace();
                let at = num(p.next().unwrap_or(""))? as u32;
                let width = num(p.next().unwrap_or(""))? as u8;
                let k = num(p.next().unwrap_or(""))?;
                let mut val = Val::num(k);
                for t in p {
                    let (c, n) = match t.split_at(1) {
                        ("+", n) => (1, n),
                        ("-", n) => (-1, n),
                        _ => return Err(err(i, "bad FIXUP term")),
                    };
                    let sym = if n.starts_with('\'') { Sym::Ext(n.trim_matches('\'').to_string()) } else { Sym::Label(n.to_string()) };
                    val.syms.push((c, sym));
                }
                m.fixups.push(Fixup { at, width, val, line: 0 });
            }
            "END" => break,
            _ => return Err(err(i, &format!("unknown record {}", kw))),
        }
    }
    if m.locations.is_empty() {
        return Err(format!("{}: no LOCATION records", file));
    }
    Ok(m)
}
