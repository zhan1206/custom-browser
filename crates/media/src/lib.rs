// ============================================================
// Media & Graphics - Video/Audio/Canvas/WebGL/Font rendering
//
// Video: H.264/H.265/AV1/VP9 via FFmpeg abstraction layer
// Audio: AAC/MP3/Opus/Vorbis decoding + Web Audio API
// Canvas: 2D context (paths, gradients, transforms) + WebGL 1.0/2.0
// Font: FreeType/HarfBuzz integration + WOFF/WOFF2 loading
// ============================================================

pub mod video;
pub mod audio;
pub mod canvas;
pub mod webgl;
pub mod font;
pub mod codec;
pub mod mse;  // MediaSource Extensions
pub mod webrtc; // WebRTC placeholder

use std::collections::HashMap;

/// Media playback state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaState {
    Idle,
    Loading,
    Playing,
    Paused,
    Seeking,
    Ended,
    Error,
}

/// Supported video codecs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VideoCodec {
    H264,
    H265,
    AV1,
    VP8,
    VP9,
    Theora,
}

/// Supported audio codecs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AudioCodec {
    AAC,
    MP3,
    Opus,
    Vorbis,
    FLAC,
    PCM,
}

/// Supported media container formats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerFormat {
    MP4,
    WebM,
    Ogg,
    MKV,
    AVI,
    MP3,
    WAV,
}

/// Codec capabilities query result
#[derive(Debug, Clone)]
pub struct CodecCapabilities {
    pub video_codecs: Vec<VideoCodec>,
    pub audio_codecs: Vec<AudioCodec>,
    pub containers: Vec<ContainerFormat>,
    pub hardware_accelerated: bool,
}

/// Media codec registry
pub struct CodecRegistry {
    capabilities: CodecCapabilities,
    /// Codec -> availability flag
    available_codecs: HashMap<String, bool>,
}

impl CodecRegistry {
    pub fn new() -> Self {
        let mut registry = CodecRegistry {
            capabilities: CodecCapabilities {
                video_codecs: Vec::new(),
                audio_codecs: Vec::new(),
                containers: Vec::new(),
                hardware_accelerated: false,
            },
            available_codecs: HashMap::new(),
        };
        registry.detect_capabilities();
        registry
    }

    /// Detect available codecs on the system
    fn detect_capabilities(&mut self) {
        // FFmpeg-based detection (via abstracted backend)
        // In production, query FFmpeg for available decoders
        self.capabilities.video_codecs = vec![
            VideoCodec::H264,
            VideoCodec::VP8,
            VideoCodec::VP9,
            VideoCodec::AV1,
        ];
        self.capabilities.audio_codecs = vec![
            AudioCodec::AAC,
            AudioCodec::MP3,
            AudioCodec::Opus,
            AudioCodec::Vorbis,
        ];
        self.capabilities.containers = vec![
            ContainerFormat::MP4,
            ContainerFormat::WebM,
            ContainerFormat::Ogg,
            ContainerFormat::MP3,
        ];

        // Check for hardware acceleration
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        {
            self.capabilities.hardware_accelerated = true;
        }

        // Register codec availability
        for codec in &self.capabilities.video_codecs {
            self.available_codecs.insert(format!("{:?}", codec), true);
        }
        for codec in &self.capabilities.audio_codecs {
            self.available_codecs.insert(format!("{:?}", codec), true);
        }
    }

    /// Check if a specific codec is available
    pub fn is_codec_available(&self, codec: &str) -> bool {
        self.available_codecs.get(codec).copied().unwrap_or(false)
    }

    /// Get full capabilities report
    pub fn capabilities(&self) -> &CodecCapabilities {
        &self.capabilities
    }

    /// Check if the system supports hardware-accelerated decoding
    pub fn has_hardware_acceleration(&self) -> bool {
        self.capabilities.hardware_accelerated
    }
}

impl Default for CodecRegistry {
    fn default() -> Self {
        Self::new()
    }
}
