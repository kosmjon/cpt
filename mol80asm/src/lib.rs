//! mol80asm: a compiler for CPT Corporation's MOL/8080 (Machine Oriented Language), written
//! from the 1980 MOL80 manual (`.kiro/specs/mol80-assembler/`), with a linker.
//!
//! * [`module::compile`] compiles one module (one source file, TITLE ... END) into a
//!   relocatable [`module::Module`].
//! * [`object`] writes and reads modules as text object files.
//! * [`link::link`] places modules and locations and produces a memory [`link::Image`].
//! * [`build`] does all three for a set of source files and a link script.

pub mod asm;
pub mod chars;
pub mod gen;
pub mod link;
pub mod module;
pub mod object;
pub mod source;
pub mod syntax;

pub use link::{Image, Script};
pub use module::{Module, Msg, Options};

/// The result of [`build`].
pub struct BuildOutput {
    pub modules: Vec<Module>,
    /// The linked image, if every module compiled without errors and the link succeeded.
    pub image: Option<Image>,
    /// Link errors.
    pub link_errors: Vec<String>,
}

impl BuildOutput {
    /// All messages as `file:line: text` lines.
    pub fn render_messages(&self) -> String {
        let mut s = String::new();
        for m in &self.modules {
            for msg in &m.msgs {
                let kind = if msg.warning { "warning" } else { "error" };
                s.push_str(&format!("{}:{}: {}: {}\n", m.file, msg.line, kind, msg.text));
            }
        }
        for e in &self.link_errors {
            s.push_str(&format!("link: error: {}\n", e));
        }
        s
    }
    pub fn ok(&self) -> bool {
        self.image.is_some()
    }
}

/// Compile source files (name, text) and link them with an optional link script.
pub fn build(files: &[(String, String)], script: Option<&str>, opts: &Options) -> BuildOutput {
    let modules: Vec<Module> = files.iter().map(|(n, s)| module::compile(n, s, opts)).collect();
    let mut out = BuildOutput { modules, image: None, link_errors: Vec::new() };
    if out.modules.iter().any(|m| m.has_errors()) {
        return out;
    }
    let sc = match script.map(Script::parse).transpose() {
        Ok(s) => s.unwrap_or_default(),
        Err(e) => {
            out.link_errors.push(e);
            return out;
        }
    };
    match link::link(&out.modules, &sc) {
        Ok(img) => out.image = Some(img),
        Err(es) => out.link_errors = es,
    }
    out
}

/// Compile and link one source file at address 0 (or as its link script says).
pub fn build_one(file: &str, src: &str, script: Option<&str>) -> BuildOutput {
    build(&[(file.to_string(), src.to_string())], script, &Options::default())
}

/// Compile and link the source file at `path`, with the link script next to it (same name,
/// `.lnk`) if there is one. Returns the image, or the messages as text.
pub fn build_path(path: &str) -> Result<Image, String> {
    let src = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path, e))?;
    let lnk = std::path::Path::new(path).with_extension("lnk");
    let script = std::fs::read_to_string(&lnk).ok();
    let out = build_one(path, &src, script.as_deref());
    out.image.clone().ok_or_else(|| out.render_messages())
}
