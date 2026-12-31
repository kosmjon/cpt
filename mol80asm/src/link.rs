//! The linker: places the locations of compiled modules at absolute addresses, binds the
//! external names, and produces a memory image (TOOL-1; decision Q6).
//!
//! The manual describes the linker only by what it consumes (locations with sizes and
//! alignments, EXTERNAL ADDRESSES). Placement is therefore given by a link script, one
//! directive per line (`*` lines are comments):
//!
//! ```text
//! ORIGIN 0F72.H;                  next unplaced item goes here
//! MODULE 'MT CORE' 0F72.H;        the main location of the module titled 'MT CORE'
//! LOCATION 'MT TIMER' 04F1.H;     a named location (shared by every module that names it)
//! WORK 'MT CORE' 2000.H;          the WORK location of a module
//! EXTERNAL 'XILA' 0070.H;         an external name defined outside the linked modules
//! INTERRUPTS OFF;                 do not write JMP instructions for ENTRY(n)
//! ```
//!
//! Main locations without a MODULE directive follow each other from the current origin, in
//! the order the modules are given. Named and WORK locations without a directive follow all
//! main locations, each aligned as its LOCATION statement requires. For each ENTRY(n) the
//! linker writes `JMP handler` (195 lo hi) at address 8n (our convention: the manual says
//! only that the handler "is associated with" the interrupt address).

use crate::module::{LocKind, Module};
use crate::syntax::{Sym, Val};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Default)]
pub struct Script {
    pub modules: HashMap<String, u32>,
    pub locations: HashMap<String, u32>,
    pub work: HashMap<String, u32>,
    pub externals: HashMap<String, u32>,
    pub origin: u32,
    pub no_interrupts: bool,
}

fn parse_addr(s: &str) -> Result<u32, String> {
    let toks = crate::syntax::tokenize(s)?;
    let mut p = crate::syntax::Parser::new(&toks);
    let v = p.int_expr()?;
    if !p.at_end() || !(0..=0xFFFF).contains(&v) {
        return Err(format!("{} is not an address", s));
    }
    Ok(v as u32)
}

/// Split `'quoted name' rest` into the name (blanks kept) and the rest.
fn quoted(s: &str) -> Result<(String, &str), String> {
    let s = s.trim_start();
    let r = s.strip_prefix('\'').ok_or("expected a quoted name")?;
    let end = r.find('\'').ok_or("unterminated name")?;
    Ok((r[..end].to_string(), &r[end + 1..]))
}

impl Script {
    pub fn parse(text: &str) -> Result<Script, String> {
        let mut sc = Script::default();
        for (i, line) in text.lines().enumerate() {
            let l = line.trim();
            if l.is_empty() || l.starts_with('*') {
                continue;
            }
            let l = l.split(';').next().unwrap().trim();
            let err = |e: String| format!("link script line {}: {}", i + 1, e);
            let (kw, rest) = l.split_once(' ').unwrap_or((l, ""));
            match kw {
                "ORIGIN" => sc.origin = parse_addr(rest.trim()).map_err(err)?,
                "MODULE" => {
                    let (n, r) = quoted(rest).map_err(err)?;
                    sc.modules.insert(n, parse_addr(r.trim()).map_err(err)?);
                }
                "LOCATION" => {
                    let (n, r) = quoted(rest).map_err(err)?;
                    sc.locations.insert(n, parse_addr(r.trim()).map_err(err)?);
                }
                "WORK" => {
                    let (n, r) = quoted(rest).map_err(err)?;
                    sc.work.insert(n, parse_addr(r.trim()).map_err(err)?);
                }
                "EXTERNAL" => {
                    let (n, r) = quoted(rest).map_err(err)?;
                    let n: String = n.chars().filter(|c| *c != ' ').collect();
                    sc.externals.insert(n, parse_addr(r.trim()).map_err(err)?);
                }
                "INTERRUPTS" if rest.trim() == "OFF" => sc.no_interrupts = true,
                _ => return Err(err(format!("unknown directive {}", kw))),
            }
        }
        Ok(sc)
    }
}

/// A linked memory image.
#[derive(Debug, Clone, Default)]
pub struct Image {
    /// Lowest address written.
    pub origin: u16,
    /// Bytes from `origin` to the highest address written (gaps are zero).
    pub bytes: Vec<u8>,
    /// Which bytes were written (false for gaps and for storage locations).
    pub emitted: Vec<bool>,
    /// External names and their addresses.
    pub entries: BTreeMap<String, u16>,
    /// Address of each module's main location, by title.
    pub modules: Vec<(String, u16, u16)>,
    /// Named locations and their addresses and sizes.
    pub locations: Vec<(String, u16, u32)>,
}

impl Image {
    pub fn byte_at(&self, addr: u16) -> Option<u8> {
        let i = addr.checked_sub(self.origin)? as usize;
        if *self.emitted.get(i)? {
            Some(self.bytes[i])
        } else {
            None
        }
    }
}

/// Link modules into an image. Returns the image or the error messages.
pub fn link(mods: &[Module], script: &Script) -> Result<Image, Vec<String>> {
    let mut errs = Vec::new();
    // 1. main locations
    let mut base: Vec<Vec<Option<u32>>> = mods.iter().map(|m| vec![None; m.locations.len()]).collect();
    let mut cursor = script.origin;
    for (i, m) in mods.iter().enumerate() {
        let a = match script.modules.get(&m.title) {
            Some(a) => *a,
            None => {
                let a = cursor;
                cursor += m.code.len() as u32;
                a
            }
        };
        base[i][0] = Some(a);
    }
    let code_end = mods
        .iter()
        .enumerate()
        .map(|(i, m)| base[i][0].unwrap() + m.code.len() as u32)
        .max()
        .unwrap_or(script.origin)
        .max(cursor);
    // 2. named locations (shared by name), WORK locations, DUMMY (offsets: base 0)
    let mut named: BTreeMap<String, (u32, u32)> = BTreeMap::new(); // name -> (size, align)
    let mut order: Vec<String> = Vec::new();
    for m in mods {
        for l in &m.locations {
            let key = match &l.kind {
                LocKind::Named(n) => n.clone(),
                LocKind::Work => format!("WORK({})", m.title),
                _ => continue,
            };
            let e = named.entry(key.clone()).or_insert_with(|| {
                order.push(key.clone());
                (0, 1)
            });
            e.0 = e.0.max(l.size);
            e.1 = e.1.max(l.align);
        }
    }
    let mut loc_addr: HashMap<String, u32> = HashMap::new();
    let mut next = code_end;
    let mut locations_out = Vec::new();
    for key in &order {
        let (size, align) = named[key];
        let fixed = if let Some(t) = key.strip_prefix("WORK(").and_then(|r| r.strip_suffix(')')) {
            script.work.get(t).copied()
        } else {
            script.locations.get(key).copied()
        };
        let a = match fixed {
            Some(a) => {
                if a % align != 0 {
                    errs.push(format!("location {} at {:04X}H is not aligned to {}", key, a, align));
                }
                a
            }
            None => {
                let a = (next + align - 1) / align * align;
                next = a + size;
                a
            }
        };
        loc_addr.insert(key.clone(), a);
        locations_out.push((key.clone(), a as u16, size));
    }
    for (i, m) in mods.iter().enumerate() {
        for (j, l) in m.locations.iter().enumerate() {
            match &l.kind {
                LocKind::Named(n) => base[i][j] = Some(loc_addr[n]),
                LocKind::Work => base[i][j] = Some(loc_addr[&format!("WORK({})", m.title)]),
                LocKind::Dummy => base[i][j] = Some(0),
                LocKind::Main => {}
            }
        }
    }
    // 3. external names
    let mut ext: BTreeMap<String, u16> = BTreeMap::new();
    for (n, a) in &script.externals {
        ext.insert(n.clone(), *a as u16);
    }
    for (i, m) in mods.iter().enumerate() {
        for (n, off) in &m.entries {
            let a = (base[i][0].unwrap() + off) as u16;
            if let Some(old) = ext.get(n) {
                if *old != a && !script.externals.contains_key(n) {
                    errs.push(format!("external name '{}' is defined twice ({:04X}H and {:04X}H)", n, old, a));
                }
                continue;
            }
            ext.insert(n.clone(), a);
        }
    }
    // 4. the image
    let lo = mods
        .iter()
        .enumerate()
        .filter(|(_, m)| !m.code.is_empty())
        .map(|(i, _)| base[i][0].unwrap())
        .chain(
            mods.iter()
                .flat_map(|m| m.interrupts.iter())
                .filter(|_| !script.no_interrupts)
                .map(|(n, _)| *n as u32 * 8),
        )
        .min()
        .unwrap_or(0);
    let mut mem: BTreeMap<u32, u8> = BTreeMap::new();
    let put = |mem: &mut BTreeMap<u32, u8>, a: u32, b: u8, errs: &mut Vec<String>, who: &str| {
        if a > 0xFFFF {
            errs.push(format!("{}: address {:X}H is outside memory", who, a));
            return;
        }
        if mem.insert(a, b).is_some() {
            errs.push(format!("{}: address {:04X}H is written twice", who, a));
        }
    };
    let mut modules_out = Vec::new();
    for (i, m) in mods.iter().enumerate() {
        let b0 = base[i][0].unwrap();
        modules_out.push((m.title.clone(), b0 as u16, m.code.len() as u16));
        let mut code = m.code.clone();
        for f in &m.fixups {
            let v = match resolve(&f.val, m, &base[i], &ext) {
                Ok(v) => v,
                Err(e) => {
                    errs.push(format!("{}: {}", m.title, e));
                    continue;
                }
            };
            let at = f.at as usize;
            if f.width == 1 {
                code[at] = (v & 0xFF) as u8;
            } else {
                code[at] = (v & 0xFF) as u8;
                code[at + 1] = ((v >> 8) & 0xFF) as u8;
            }
        }
        for (k, b) in code.iter().enumerate() {
            put(&mut mem, b0 + k as u32, *b, &mut errs, &m.title);
        }
        if !script.no_interrupts {
            for (n, off) in &m.interrupts {
                let a = b0 + off;
                let v = *n as u32 * 8;
                put(&mut mem, v, 195, &mut errs, &m.title);
                put(&mut mem, v + 1, (a & 0xFF) as u8, &mut errs, &m.title);
                put(&mut mem, v + 2, (a >> 8) as u8, &mut errs, &m.title);
            }
        }
    }
    if !errs.is_empty() {
        return Err(errs);
    }
    let hi = mem.keys().next_back().copied().unwrap_or(lo);
    let lo = mem.keys().next().copied().unwrap_or(lo);
    let n = if mem.is_empty() { 0 } else { (hi - lo + 1) as usize };
    let mut bytes = vec![0u8; n];
    let mut emitted = vec![false; n];
    for (a, b) in mem {
        bytes[(a - lo) as usize] = b;
        emitted[(a - lo) as usize] = true;
    }
    Ok(Image { origin: lo as u16, bytes, emitted, entries: ext, modules: modules_out, locations: locations_out })
}

fn resolve(v: &Val, m: &Module, base: &[Option<u32>], ext: &BTreeMap<String, u16>) -> Result<i64, String> {
    let mut x = v.k;
    for (c, s) in &v.syms {
        let a = match s {
            Sym::Label(l) => match m.labels.get(l) {
                Some((loc, off)) => base[*loc].unwrap() as i64 + *off as i64,
                None => return Err(format!("E108 {} has not been defined as a label.", l)),
            },
            Sym::Ext(n) => match ext.get(n) {
                Some(a) => *a as i64,
                None => return Err(format!("external name '{}' is not defined", n)),
            },
        };
        x += c * a;
    }
    Ok(x)
}
