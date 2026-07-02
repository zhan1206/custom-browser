// ============================================================
// Codec Abstraction Layer - FFmpeg integration
//
// Provides a unified interface for audio/video codec operations.
// Abstracts FFmpeg behind a trait to allow future replacement.
// ============================================================

use crate::{VideoCodec, AudioCodec, ContainerFormat};

/// Abstract codec backend (FFmpeg by default)
pub trait CodecBackend: Send {
    /// Check if a video codec is supported
    fn supports_video_codec(&self, codec: VideoCodec) -> bool;
    /// Check if an audio codec is supported
    fn supports_audio_codec(&self, codec: AudioCodec) -> bool;
    /// Check if a container format is supported
    fn supports_container(&self, container: ContainerFormat) -> bool;
    /// Get backend name and version
    fn backend_info(&self) -> (String, String);
}

/// FFmpeg codec backend
pub struct FFmpegBackend {
    version: String,
}

impl FFmpegBackend {
    pub fn new() -> Self {
        FFmpegBackend {
            version: "6.1".to_string(), // Target FFmpeg version
        }
    }

    /// Detect FFmpeg installation
    pub fn detect() -> Option<Self> {
        // TODO: Check for FFmpeg libraries:
        // - Windows: libavcodec.dll, libavformat.dll, libswscale.dll
        // - macOS: libavcodec.dylib (via Homebrew or bundled)
        // - Linux: libavcodec.so (via system package or bundled)
        Some(FFmpegBackend::new())
    }
}

impl CodecBackend for FFmpegBackend {
    fn supports_video_codec(&self, codec: VideoCodec) -> bool {
        match codec {
            VideoCodec::H264 => true,
            VideoCodec::H265 => true,
            VideoCodec::AV1 => true,
            VideoCodec::VP8 => true,
            VideoCodec::VP9 => true,
            VideoCodec::Theora => true,
        }
    }

    fn supports_audio_codec(&self, codec: AudioCodec) -> bool {
        match codec {
            AudioCodec::AAC => true,
            AudioCodec::MP3 => true,
            AudioCodec::Opus => true,
            AudioCodec::Vorbis => true,
            AudioCodec::FLAC => true,
            AudioCodec::PCM => true,
        }
    }

    fn supports_container(&self, container: ContainerFormat) -> bool {
        match container {
            ContainerFormat::MP4 | ContainerFormat::WebM | ContainerFormat::Ogg
            | ContainerFormat::MKV | ContainerFormat::MP3 | ContainerFormat::WAV
            | ContainerFormat::AVI => true,
        }
    }

    fn backend_info(&self) -> (String, String) {
        ("FFmpeg".to_string(), self.version.clone())
    }
}
