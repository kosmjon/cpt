//! Transpilation of a linked program to standard Intel 8080 assembly (TOOL-2, criterion 3),
//! so that another assembler can cross-check the bytes. Each module's code is written at its
//! linked address; a source line's bytes become instructions, or DB when the line defines
//! data. The MOL source is kept as comments.

use crate::link::Image;
use crate::module::Module;

/// Hex numbers that start with a letter get a leading 0 (FA00H -> 0FA00H).
fn hexify(text: &str) -> String {
    text.split(' ')
        .map(|w| {
            let parts: Vec<String> = w
                .split(',')
                .map(|p| {
                    if p.len() > 1
                        && p.ends_with('H')
                        && p.starts_with(|c: char| c.is_ascii_alphabetic())
                        && p[..p.len() - 1].chars().all(|c| c.is_ascii_hexdigit())
                    {
                        format!("0{}", p)
                    } else {
                        p.to_string()
                    }
                })
                .collect();
            parts.join(",")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn transpile(mods: &[Module], img: &Image) -> String {
    let mut s = String::from("; Intel 8080 assembly written by mol80asm --asm\n");
    for (m, (title, base, _)) in mods.iter().zip(&img.modules) {
        s.push_str(&format!("\n; ---- module '{}' ({})\n", title, m.file));
        s.push_str(&format!("        ORG     {}\n", hexify(&format!("{:04X}H", base))));
        for l in &m.listing {
            if l.number.is_none() || l.loc != 0 || l.bytes.is_empty() {
                continue;
            }
            let at = *base as usize + l.offset as usize;
            let bytes: Vec<u8> = (0..l.bytes.len()).map(|k| img.byte_at((at + k) as u16).unwrap_or(0)).collect();
            let src = l.text.trim_end();
            let mut first = true;
            let mut comment = |first: &mut bool| -> String {
                if std::mem::take(first) {
                    format!("  ; {}", src)
                } else {
                    String::new()
                }
            };
            if l.data {
                for chunk in bytes.chunks(8) {
                    let v: Vec<String> = chunk.iter().map(|b| hexify(&format!("{:02X}H", b))).collect();
                    let c = comment(&mut first);
                    s.push_str(&format!("        DB      {}{}\n", v.join(","), c));
                }
                continue;
            }
            let mut k = 0;
            while k < bytes.len() {
                let len = i8080_isa::lookup(bytes[k]).len as usize;
                if k + len > bytes.len() {
                    let v: Vec<String> = bytes[k..].iter().map(|b| hexify(&format!("{:02X}H", b))).collect();
                    let c = comment(&mut first);
                    s.push_str(&format!("        DB      {}{}\n", v.join(","), c));
                    break;
                }
                let (text, _) = i8080_isa::disassemble(&bytes[k..]);
                let mut parts = text.splitn(2, ' ');
                let op = parts.next().unwrap_or("");
                let args = hexify(parts.next().unwrap_or(""));
                let c = comment(&mut first);
                s.push_str(&format!("        {:<7} {}{}\n", op, args, c).replace("  \n", "\n"));
                k += len;
            }
        }
    }
    // the JMP the linker writes for each ENTRY(n)
    for (m, (_, base, _)) in mods.iter().zip(&img.modules) {
        for (n, off) in &m.interrupts {
            let v = *n as usize * 8;
            if img.byte_at(v as u16) == Some(195) {
                s.push_str(&format!("\n; ---- ENTRY({}) of '{}'\n", n, m.title));
                s.push_str(&format!("        ORG     {}\n", hexify(&format!("{:04X}H", v))));
                s.push_str(&format!("        JMP     {}\n", hexify(&format!("{:04X}H", *base as u32 + off))));
            }
        }
    }
    s.push_str("        END\n");
    s
}
