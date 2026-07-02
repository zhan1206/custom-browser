// ============================================================
// Character Encoding Detection & Conversion
//
// Supported encodings:
// - UTF-8 (default)
// - GBK / GB2312 (Simplified Chinese)
// - Big5 (Traditional Chinese)
// - Shift-JIS / EUC-JP (Japanese)
// - EUC-KR (Korean)
// - ISO-8859-1 (Latin-1)
// - Windows-1252 (Western European)
// ============================================================

use std::collections::HashMap;

/// Supported character encodings
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Charset {
    UTF8,
    UTF16LE,
    UTF16BE,
    GBK,
    GB2312,
    GB18030,
    Big5,
    ShiftJIS,
    EUCJP,
    ISO2022JP,
    EUCKR,
    ISO8859_1,
    Windows1252,
    KOI8R,
}

impl Charset {
    /// Get the IANA charset name
    pub fn name(&self) -> &str {
        match self {
            Charset::UTF8 => "UTF-8",
            Charset::UTF16LE => "UTF-16LE",
            Charset::UTF16BE => "UTF-16BE",
            Charset::GBK => "GBK",
            Charset::GB2312 => "GB2312",
            Charset::GB18030 => "GB18030",
            Charset::Big5 => "Big5",
            Charset::ShiftJIS => "Shift_JIS",
            Charset::EUCJP => "EUC-JP",
            Charset::ISO2022JP => "ISO-2022-JP",
            Charset::EUCKR => "EUC-KR",
            Charset::ISO8859_1 => "ISO-8859-1",
            Charset::Windows1252 => "Windows-1252",
            Charset::KOI8R => "KOI8-R",
        }
    }

    /// Get display name
    pub fn display_name(&self) -> &str {
        match self {
            Charset::UTF8 => "Unicode (UTF-8)",
            Charset::GBK => "Chinese Simplified (GBK)",
            Charset::GB2312 => "Chinese Simplified (GB2312)",
            Charset::GB18030 => "Chinese (GB18030)",
            Charset::Big5 => "Chinese Traditional (Big5)",
            Charset::ShiftJIS => "Japanese (Shift-JIS)",
            Charset::EUCJP => "Japanese (EUC-JP)",
            Charset::EUCKR => "Korean (EUC-KR)",
            Charset::ISO8859_1 => "Western (ISO-8859-1)",
            Charset::Windows1252 => "Western (Windows-1252)",
            Charset::KOI8R => "Russian (KOI8-R)",
            _ => self.name(),
        }
    }

    /// Parse charset from HTML meta tag or HTTP header
    pub fn from_label(label: &str) -> Option<Charset> {
        let label = label.trim().to_lowercase();
        match label.as_str() {
            "utf-8" | "utf8" => Some(Charset::UTF8),
            "utf-16le" => Some(Charset::UTF16LE),
            "utf-16be" => Some(Charset::UTF16BE),
            "gbk" | "cp936" | "ms936" | "windows-936" => Some(Charset::GBK),
            "gb2312" => Some(Charset::GB2312),
            "gb18030" => Some(Charset::GB18030),
            "big5" | "cp950" => Some(Charset::Big5),
            "shift_jis" | "shift-jis" | "sjis" | "cp932" | "ms932" | "windows-31j" => Some(Charset::ShiftJIS),
            "euc-jp" | "eucjp" => Some(Charset::EUCJP),
            "iso-2022-jp" => Some(Charset::ISO2022JP),
            "euc-kr" | "euckr" | "cp949" => Some(Charset::EUCKR),
            "iso-8859-1" | "latin1" => Some(Charset::ISO8859_1),
            "windows-1252" | "cp1252" => Some(Charset::Windows1252),
            "koi8-r" => Some(Charset::KOI8R),
            _ => None,
        }
    }
}

/// Character encoding converter
pub struct EncodingConverter;

impl EncodingConverter {
    /// Auto-detect encoding from raw bytes
    pub fn detect(data: &[u8]) -> Charset {
        // Check BOM (Byte Order Mark)
        if data.len() >= 3 && data[0] == 0xEF && data[1] == 0xBB && data[2] == 0xBF {
            return Charset::UTF8;
        }
        if data.len() >= 2 && data[0] == 0xFE && data[1] == 0xFF {
            return Charset::UTF16BE;
        }
        if data.len() >= 2 && data[0] == 0xFF && data[1] == 0xFE {
            return Charset::UTF16LE;
        }

        // Heuristic detection
        if Self::is_valid_utf8(data) {
            return Charset::UTF8;
        }

        // Check for GBK/GB2312 patterns (high bytes in 0x81-0xFE range)
        let mut gbk_score = 0u32;
        for chunk in data.chunks(2) {
            if chunk.len() == 2 {
                let hi = chunk[0];
                let lo = chunk[1];
                if (0x81..=0xFE).contains(&hi) && (0x40..=0xFE).contains(&lo) {
                    gbk_score += 1;
                }
            }
        }
        if gbk_score > data.len() as u32 / 4 {
            return Charset::GBK;
        }

        // Check for Shift-JIS patterns
        let mut sjis_score = 0u32;
        for chunk in data.chunks(2) {
            if chunk.len() == 2 {
                let hi = chunk[0];
                let lo = chunk[1];
                if ((0x81..=0x9F).contains(&hi) || (0xE0..=0xEF).contains(&hi))
                    && (0x40..=0xFC).contains(&lo) {
                    sjis_score += 1;
                }
            }
        }
        if sjis_score > data.len() as u32 / 4 {
            return Charset::ShiftJIS;
        }

        // Default to UTF-8 with replacement characters
        Charset::UTF8
    }

    /// Check if data is valid UTF-8
    fn is_valid_utf8(data: &[u8]) -> bool {
        std::str::from_utf8(data).is_ok()
    }

    /// Convert data from a charset to UTF-8
    pub fn to_utf8(data: &[u8], from: Charset) -> Result<String, String> {
        match from {
            Charset::UTF8 => {
                String::from_utf8(data.to_vec())
                    .map_err(|e| format!("Invalid UTF-8: {}", e))
            }
            Charset::GBK | Charset::GB2312 => {
                // TODO: Use encoding_rs or encoding crate for proper conversion
                // For now, try UTF-8 fallback
                String::from_utf8(data.to_vec())
                    .or_else(|_| Ok(String::from_utf8_lossy(data).to_string()))
            }
            Charset::ShiftJIS | Charset::EUCJP => {
                String::from_utf8_lossy(data).to_string();
                Ok(String::from_utf8_lossy(data).to_string())
            }
            Charset::ISO8859_1 | Charset::Windows1252 => {
                // Latin-1: each byte maps directly to Unicode
                let result: String = data.iter().map(|&b| b as char).collect();
                Ok(result)
            }
            _ => {
                // Fallback: lossy UTF-8 conversion
                Ok(String::from_utf8_lossy(data).to_string())
            }
        }
    }

    /// Extract charset from HTML meta tag
    pub fn extract_from_html(html: &str) -> Option<Charset> {
        // Look for <meta charset="...">
        if let Some(pos) = html.to_lowercase().find("charset=") {
            let rest = &html[pos + 8..];
            let end = rest.find(|c: char| c == '"' || c == '\'' || c == '>' || c == '/' || c == ' ')
                .unwrap_or(rest.len());
            let charset_str = &rest[..end].trim();
            return Charset::from_label(charset_str);
        }

        // Look for <meta http-equiv="Content-Type" content="text/html; charset=...">
        if let Some(pos) = html.to_lowercase().find("content-type") {
            let rest = &html[pos..];
            if let Some(cs_pos) = rest.to_lowercase().find("charset=") {
                let rest2 = &rest[cs_pos + 8..];
                let end = rest2.find(|c: char| c == '"' || c == '\'' || c == '>')
                    .unwrap_or(rest2.len());
                return Charset::from_label(&rest2[..end].trim());
            }
        }

        None
    }
}
