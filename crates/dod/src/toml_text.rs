//! Reads TOML that a person wrote. The library's own error quotes the line it stopped at, which
//! may hold a secret, so dod names that line's number and what is wrong with it.

use toml::Table;

pub fn table(text: &str) -> Result<Table, String> {
    text.parse().map_err(|why: toml::de::Error| {
        let start = why.span().map_or(0, |span| span.start);
        let before = text.bytes().take(start).filter(|byte| *byte == b'\n');
        format!("line {}: {}", before.count() + 1, why.message())
    })
}
