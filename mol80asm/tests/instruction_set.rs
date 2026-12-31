//! Every row of the manual's instruction-set appendix (`instruction-set.tsv`, pp. 71-99):
//! the prototype form is instantiated, compiled, and its bytes compared with the printed
//! object code (TOOL-4, TOOL-6).
//!
//! Instantiation (as in `instruction-set.md`): b->B c->C d->D h->H bc->BC de->DE hl->HL,
//! n=7 nn=1000 m=2, s/loop/rel/rel2 = label LAB (0100H), rel1 = label LAB2 (0107H),
//! abs=4096 abs1=20 abs2=13 offset=5; library names ('XILA', 'GNJUMP', ...) are external
//! names defined by the link script; `end` is the address after the statement.

use mol80asm::{build, Options};

const LAB: i64 = 0x100;
const LAB2: i64 = 0x107;
const LIB: i64 = 0x2000;

fn instantiate(form: &str) -> String {
    let mut out = String::new();
    let cs: Vec<char> = form.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '\'' {
            let st = i;
            i += 1;
            while i < cs.len() && cs[i] != '\'' {
                i += 1;
            }
            i += 1;
            out.extend(&cs[st..i.min(cs.len())]);
            continue;
        }
        if c.is_ascii_lowercase() {
            let st = i;
            while i < cs.len() && (cs[i].is_ascii_lowercase() || cs[i].is_ascii_digit()) {
                i += 1;
            }
            let w: String = cs[st..i].iter().collect();
            let v = match w.as_str() {
                "b" => "B",
                "c" => "C",
                "d" => "D",
                "h" => "H",
                "bc" => "BC",
                "de" => "DE",
                "hl" => "HL",
                "n" => "7",
                "nn" => "1000",
                "m" => "2",
                "s" | "loop" | "rel" | "rel2" => "LAB",
                "rel1" => "LAB2",
                "abs" => "4096",
                "abs1" => "20",
                "abs2" => "13",
                "offset" => "5",
                _ => &w,
            };
            out.push_str(v);
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn lib_addr(name: &str) -> i64 {
    // each library name gets its own address
    LIB + (name.bytes().map(|b| b as i64).sum::<i64>() % 64) * 4
}

/// The expected bytes from the object-code column; None if a token cannot be evaluated.
fn expected(obj: &str, start: i64, nbytes: i64) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for tok in obj.split_whitespace() {
        let (star, t) = match tok.strip_prefix('*') {
            Some(t) => (true, t),
            None => (false, tok),
        };
        let v: i64 = if t.starts_with('\'') && t.ends_with('\'') {
            lib_addr(&t[1..t.len() - 1])
        } else {
            let (neg, t2) = match t.strip_prefix('-') {
                Some(r) if r.parse::<i64>().is_err() => (true, r),
                _ => (false, t),
            };
            let v = match t2 {
                "n" => 7,
                "nn" => 1000,
                "m" => 2,
                "abs" => 4096,
                "abs1" => 20,
                "abs2" => 13,
                "offset" => 5,
                "s" | "loop" | "rel" | "rel2" => LAB,
                "rel1" => LAB2,
                "end" => start + nbytes,
                "(rel+abs)" => LAB + 4096,
                "(abs1-abs2)" => 7,
                "(rel1-rel2)" => LAB2 - LAB,
                "(s+offset)" => LAB + 5,
                x => x.parse().ok()?,
            };
            if neg {
                -v
            } else {
                v
            }
        };
        if star {
            let w = v & 0xFFFF;
            out.push(w as u8);
            out.push((w >> 8) as u8);
        } else {
            out.push((v & 0xFF) as u8);
        }
    }
    Some(out)
}

struct Row {
    form: String,
    nbytes: i64,
    obj: String,
    page: String,
}

fn rows() -> Vec<Row> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../.kiro/specs/mol80-assembler/instruction-set.tsv");
    let text = std::fs::read_to_string(path).expect("instruction-set.tsv");
    text.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Row { form: f[1].to_string(), nbytes: f[3].parse().unwrap_or(-1), obj: f[4].to_string(), page: f[6].to_string() }
        })
        .collect()
}

/// Compile one statement after the fixed prefix; returns its bytes or the messages.
pub fn compile_at(stmt: &str, libs: &[String]) -> Result<(Vec<u8>, i64), String> {
    let src = format!(
        "       TITLE('TEST');\nLAB    PAUSE;\n       B.6(0);\nLAB2   PAUSE;\n       {};\n       END;\n",
        stmt
    );
    let mut script = String::from("ORIGIN 256;\n");
    for n in libs {
        script.push_str(&format!("EXTERNAL '{}' {};\n", n, lib_addr(n)));
    }
    script.push_str("INTERRUPTS OFF;\n");
    let out = build(&[("t.mol".into(), src)], Some(&script), &Options::default());
    match out.image {
        Some(img) => {
            let start = 0x108;
            let b = img.bytes[(start - img.origin as i64) as usize..].to_vec();
            Ok((b, start))
        }
        None => Err(out.render_messages().lines().next().unwrap_or("").to_string()),
    }
}

#[test]
fn instruction_set_appendix() {
    let mut fails = Vec::new();
    let mut pass = 0;
    for r in rows() {
        if r.form.contains("s0-sn") {
            continue; // the indexed jump has its own test (variable length)
        }
        let inst = instantiate(&r.form);
        let libs: Vec<String> = r
            .obj
            .split_whitespace()
            .filter_map(|t| t.strip_prefix("*'").and_then(|x| x.strip_suffix('\'')))
            .map(|s| s.to_string())
            .collect();
        let truncated = r.obj.contains("...");
        let got = compile_at(&inst, &libs);
        let (bytes, start) = match got {
            Ok(x) => x,
            Err(e) => {
                fails.push(format!("p{} {:28} as {:28} rejected: {}", r.page, r.form, inst, e));
                continue;
            }
        };
        if r.form == "CALL(n)" {
            // decision Q1: CALL(0)-CALL(7) is the restart (p. 53), not the appendix's 205 n
            assert_eq!(bytes, vec![0xC7 | (7 << 3)], "CALL(7) is RST 7");
            pass += 1;
            continue;
        }
        let ok = if truncated {
            // the listing cuts the object code off; the last visible number may be partial
            let vis: Vec<u8> = r
                .obj
                .split_whitespace()
                .filter(|t| !t.contains("..."))
                .filter_map(|t| t.parse::<u8>().ok())
                .collect();
            bytes.len() as i64 == r.nbytes && bytes.starts_with(&vis)
        } else {
            let exp = expected(&r.obj, start, bytes.len() as i64).expect("object code");
            bytes == exp
        };
        if ok {
            pass += 1;
        } else {
            fails.push(format!("p{} {:28} as {:28} got {:?} expected {}", r.page, r.form, inst, bytes, r.obj));
        }
    }
    if !fails.is_empty() {
        panic!("{} rows pass, {} fail:\n{}", pass, fails.len(), fails.join("\n"));
    }
}
