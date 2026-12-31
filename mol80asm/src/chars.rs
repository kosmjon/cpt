//! The MOL character set (manual pp. 7-8, the /CHAR templates).
//!
//! A character constant may contain only characters defined by a /CHAR template:
//!
//! ```text
//! /CHAR 32( )
//! /CHAR 34("#$%&')
//! /CHAR 42(*+,-./)
//! /CHAR 48(0123456789:;<=>?@)
//! /CHAR 65(ABCDEFGHIJKLMNOPQRSTUVWXYZ)
//! /CHAR 91([¼]¾¢°)
//! /CHAR 97(abcdefghijklmnopqrstuvwxyz)
//! /CHAR 124(½)
//! ```
//!
//! `!`, `(`, `)` and `_` have no template; they are written "EX", "LP", "RP", "ULKB" (p. 18).

/// The value of a character in a character constant, or None if no /CHAR template defines it.
pub fn char_value(c: char) -> Option<u8> {
    match c {
        ' ' => Some(32),
        '"' | '#' | '$' | '%' | '&' | '\'' => Some(c as u8),
        '*' | '+' | ',' | '-' | '.' | '/' => Some(c as u8),
        '0'..='9' | ':' | ';' | '<' | '=' | '>' | '?' | '@' => Some(c as u8),
        'A'..='Z' => Some(c as u8),
        '[' => Some(91),
        '¼' => Some(92),
        ']' => Some(93),
        '¾' => Some(94),
        '¢' => Some(95),
        '°' => Some(96),
        'a'..='z' => Some(c as u8),
        '½' => Some(124),
        _ => None,
    }
}

/// Characters that may appear anywhere in a source line (SRC-7): the /CHAR set plus the
/// characters that MOL uses as delimiters.
pub fn valid_source_char(c: char) -> bool {
    char_value(c).is_some() || matches!(c, '!' | '(' | ')' | '_')
}
