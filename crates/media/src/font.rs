// ============================================================
// Font Rendering - FreeType + HarfBuzz integration
//
// FreeType: Glyph rasterization (outline → bitmap)
// HarfBuzz: Text shaping (complex scripts: Arabic, Thai, Devanagari)
// WOFF/WOFF2: Web font loading and decompression
// System font fallback chain
// ============================================================

use std::collections::HashMap;

/// Font weight values
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    Thin = 100,
    ExtraLight = 200,
    Light = 300,
    Normal = 400,
    Medium = 500,
    SemiBold = 600,
    Bold = 700,
    ExtraBold = 800,
    Black = 900,
}

/// Font style
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontStyle {
    Normal,
    Italic,
    Oblique,
}

/// Font format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontFormat {
    TrueType,    // .ttf
    OpenType,    // .otf
    WOFF,        // .woff
    WOFF2,       // .woff2
    Type1,       // .pfa/.pfb
}

/// Glyph metrics
#[derive(Debug, Clone, Copy)]
pub struct GlyphMetrics {
    pub width: f32,
    pub height: f32,
    pub hori_advance: f32,
    pub vert_advance: f32,
    pub hori_bearing_x: f32,
    pub hori_bearing_y: f32,
}

/// Rendered glyph bitmap
#[derive(Debug, Clone)]
pub struct GlyphBitmap {
    pub width: u32,
    pub height: u32,
    /// 8-bit grayscale bitmap
    pub buffer: Vec<u8>,
    pub left: i32,
    pub top: i32,
    pub advance_x: f32,
}

/// Font face (loaded font)
pub struct FontFace {
    pub family: String,
    pub style: FontStyle,
    pub weight: FontWeight,
    pub format: FontFormat,
    /// Font data (TTF/OTF/WOFF bytes)
    data: Vec<u8>,
    /// Cached glyphs: char_code → bitmap
    glyph_cache: HashMap<u32, GlyphBitmap>,
    /// Font metrics
    pub ascent: f32,
    pub descent: f32,
    pub line_height: f32,
    pub units_per_em: u32,
    /// Whether this is a system font or web font
    pub is_system_font: bool,
}

impl FontFace {
    pub fn new(family: &str, style: FontStyle, weight: FontWeight, data: Vec<u8>) -> Self {
        FontFace {
            family: family.to_string(),
            style,
            weight,
            format: FontFormat::TrueType,
            data,
            glyph_cache: HashMap::new(),
            ascent: 0.0,
            descent: 0.0,
            line_height: 0.0,
            units_per_em: 2048,
            is_system_font: false,
        }
    }

    /// Rasterize a single glyph
    pub fn get_glyph(&mut self, char_code: u32, pixel_size: u32) -> Option<&GlyphBitmap> {
        // Check cache first
        if self.glyph_cache.contains_key(&char_code) {
            return self.glyph_cache.get(&char_code);
        }

        // TODO: Rasterize glyph via FreeType:
        // 1. FT_Set_Pixel_Sizes(pixel_size)
        // 2. FT_Load_Char(char_code, FT_LOAD_RENDER)
        // 3. Extract bitmap data from FT_GlyphSlot

        // Placeholder glyph
        let glyph = GlyphBitmap {
            width: pixel_size,
            height: pixel_size,
            buffer: vec![128u8; (pixel_size * pixel_size) as usize],
            left: 0,
            top: pixel_size as i32,
            advance_x: pixel_size as f32,
        };

        self.glyph_cache.insert(char_code, glyph);
        self.glyph_cache.get(&char_code)
    }

    /// Get glyph metrics without rendering
    pub fn get_glyph_metrics(&self, _char_code: u32) -> GlyphMetrics {
        GlyphMetrics {
            width: 0.0,
            height: 0.0,
            hori_advance: 0.0,
            vert_advance: 0.0,
            hori_bearing_x: 0.0,
            hori_bearing_y: 0.0,
        }
    }
}

/// Font manager - handles font loading, caching, and fallback
pub struct FontManager {
    /// Loaded fonts: family → style → weight → font
    fonts: HashMap<String, HashMap<FontStyle, HashMap<FontWeight, FontFace>>>,
    /// System font directories
    system_font_dirs: Vec<String>,
    /// Default fallback font
    default_font: Option<String>,
}

impl FontManager {
    pub fn new() -> Self {
        let mut manager = FontManager {
            fonts: HashMap::new(),
            system_font_dirs: Vec::new(),
            default_font: None,
        };
        manager.detect_system_fonts();
        manager
    }

    /// Detect system fonts
    fn detect_system_fonts(&mut self) {
        #[cfg(target_os = "windows")]
        {
            self.system_font_dirs.push("C:\\Windows\\Fonts".to_string());
        }
        #[cfg(target_os = "macos")]
        {
            self.system_font_dirs.push("/System/Library/Fonts".to_string());
            self.system_font_dirs.push("/Library/Fonts".to_string());
        }
        #[cfg(target_os = "linux")]
        {
            self.system_font_dirs.push("/usr/share/fonts".to_string());
            self.system_font_dirs.push("/usr/local/share/fonts".to_string());
        }

        // Register common system fonts as available
        self.default_font = Some("sans-serif".to_string());
    }

    /// Load a web font (WOFF/WOFF2)
    pub fn load_web_font(&mut self, family: &str, style: FontStyle, weight: FontWeight,
                          format: FontFormat, data: Vec<u8>) -> Result<(), String> {
        // TODO: Decompress WOFF2 if needed
        let mut font = FontFace::new(family, style, weight, data);
        font.format = format;
        font.is_system_font = false;

        let family_entry = self.fonts.entry(family.to_string()).or_insert_with(HashMap::new);
        let style_entry = family_entry.entry(style).or_insert_with(HashMap::new);
        style_entry.insert(weight, font);

        Ok(())
    }

    /// Get a font for rendering, with fallback
    pub fn get_font(&self, family: &str, style: FontStyle, weight: FontWeight) -> Option<&FontFace> {
        // Try exact match
        if let Some(family_fonts) = self.fonts.get(family) {
            if let Some(style_fonts) = family_fonts.get(&style) {
                if let Some(font) = style_fonts.get(&weight) {
                    return Some(font);
                }
                // Try closest weight
                if let Some(font) = style_fonts.values().next() {
                    return Some(font);
                }
            }
            // Try any style
            if let Some(style_fonts) = family_fonts.values().next() {
                if let Some(font) = style_fonts.values().next() {
                    return Some(font);
                }
            }
        }

        // Fallback to default font
        None
    }

    /// Clear glyph caches to free memory
    pub fn clear_caches(&mut self) {
        for family_fonts in self.fonts.values_mut() {
            for style_fonts in family_fonts.values_mut() {
                for font in style_fonts.values_mut() {
                    font.glyph_cache.clear();
                }
            }
        }
    }

    /// Get list of available font families
    pub fn available_families(&self) -> Vec<&String> {
        self.fonts.keys().collect()
    }
}

impl Default for FontManager {
    fn default() -> Self {
        Self::new()
    }
}
