// HTML Entities - Common HTML character entity references
// Simplified version with most common entities

use std::collections::HashMap;
use once_cell::sync::Lazy;

static ENTITIES: Lazy<HashMap<&str, char>> = Lazy::new(|| {
    let mut m = HashMap::new();
    m.insert("amp", '&');
    m.insert("lt", '<');
    m.insert("gt", '>');
    m.insert("quot", '"');
    m.insert("apos", '\'');
    m.insert("nbsp", '\u{00A0}');
    m.insert("copy", '\u{00A9}');
    m.insert("reg", '\u{00AE}');
    m.insert("trade", '\u{2122}');
    m.insert("mdash", '\u{2014}');
    m.insert("ndash", '\u{2013}');
    m.insert("lsquo", '\u{2018}');
    m.insert("rsquo", '\u{2019}');
    m.insert("ldquo", '\u{201C}');
    m.insert("rdquo", '\u{201D}');
    m.insert("hellip", '\u{2026}');
    m.insert("laquo", '\u{00AB}');
    m.insert("raquo", '\u{00BB}');
    m.insert("times", '\u{00D7}');
    m.insert("divide", '\u{00F7}');
    m.insert("plusmn", '\u{00B1}');
    m.insert("deg", '\u{00B0}');
    m.insert("middot", '\u{00B7}');
    m.insert("bull", '\u{2022}');
    m.insert("euro", '\u{20AC}');
    m.insert("pound", '\u{00A3}');
    m.insert("yen", '\u{00A5}');
    m.insert("cent", '\u{00A2}');
    m
});

/// Decode an HTML entity reference
pub fn decode_entity(entity: &str) -> Option<char> {
    // Handle numeric character references
    if entity.starts_with('#') {
        return decode_numeric(&entity[1..]);
    }
    
    // Handle named entities
    ENTITIES.get(entity).copied()
}

fn decode_numeric(num_str: &str) -> Option<char> {
    if num_str.starts_with('x') || num_str.starts_with('X') {
        // Hex
        u32::from_str_radix(&num_str[1..], 16)
            .ok()
            .and_then(std::char::from_u32)
    } else {
        // Decimal
        num_str.parse::<u32>()
            .ok()
            .and_then(std::char::from_u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_named_entities() {
        assert_eq!(decode_entity("amp"), Some('&'));
        assert_eq!(decode_entity("lt"), Some('<'));
        assert_eq!(decode_entity("gt"), Some('>'));
        assert_eq!(decode_entity("quot"), Some('"'));
    }

    #[test]
    fn test_numeric_entities() {
        assert_eq!(decode_entity("#60"), Some('<'));
        assert_eq!(decode_entity("#x3C"), Some('<'));
        assert_eq!(decode_entity("#xA9"), Some('\u{00A9}'));
    }
}
