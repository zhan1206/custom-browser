// ============================================================
// Video Pipeline - Demuxer → Decoder → Renderer
//
// Container formats: MP4, WebM, Ogg, MKV
// Video codecs: H.264, H.265, AV1, VP8, VP9
// FFmpeg abstraction layer for codec backend
// HTML5 <video> tag implementation
// ============================================================

use crate::{MediaState, VideoCodec, ContainerFormat};
use std::time::Duration;

/// Video frame in RGBA format
#[derive(Debug, Clone)]
pub struct VideoFrame {
    pub width: u32,
    pub height: u32,
    /// RGBA pixel data
    pub data: Vec<u8>,
    /// Presentation timestamp (PTS)
    pub pts: f64,
    /// Duration of this frame
    pub duration: f64,
    /// Whether this is a keyframe
    pub is_keyframe: bool,
}

/// Video decoder configuration
#[derive(Debug, Clone)]
pub struct VideoDecoderConfig {
    pub codec: VideoCodec,
    pub width: u32,
    pub height: u32,
    pub bitrate: u64,
    pub framerate: f64,
    pub pixel_format: String,
    pub codec_extra_data: Option<Vec<u8>>,
}

/// Video decoder trait - abstracted codec backend
pub trait VideoDecoder: Send {
    fn init(&mut self, config: &VideoDecoderConfig) -> Result<(), String>;
    fn decode(&mut self, encoded_data: &[u8]) -> Result<Vec<VideoFrame>, String>;
    fn flush(&mut self) -> Result<Vec<VideoFrame>, String>;
    fn reset(&mut self);
    fn close(&mut self);
}

/// FFmpeg-based video decoder (abstracted)
pub struct FFmpegVideoDecoder {
    initialized: bool,
    config: Option<VideoDecoderConfig>,
    frames_decoded: u64,
}

impl FFmpegVideoDecoder {
    pub fn new() -> Self {
        FFmpegVideoDecoder {
            initialized: false,
            config: None,
            frames_decoded: 0,
        }
    }

    /// Create decoder for a specific codec
    pub fn for_codec(codec: VideoCodec) -> Self {
        FFmpegVideoDecoder {
            initialized: false,
            config: Some(VideoDecoderConfig {
                codec,
                width: 0,
                height: 0,
                bitrate: 0,
                framerate: 30.0,
                pixel_format: "yuv420p".to_string(),
                codec_extra_data: None,
            }),
            frames_decoded: 0,
        }
    }
}

impl VideoDecoder for FFmpegVideoDecoder {
    fn init(&mut self, config: &VideoDecoderConfig) -> Result<(), String> {
        self.config = Some(config.clone());
        self.initialized = true;
        self.frames_decoded = 0;
        Ok(())
    }

    fn decode(&mut self, _encoded_data: &[u8]) -> Result<Vec<VideoFrame>, String> {
        if !self.initialized {
            return Err("Decoder not initialized".to_string());
        }
        // TODO: Integrate FFmpeg via FFI:
        // 1. avcodec_send_packet()
        // 2. avcodec_receive_frame()
        // 3. sws_scale() for YUV→RGBA conversion
        self.frames_decoded += 1;
        Ok(Vec::new())
    }

    fn flush(&mut self) -> Result<Vec<VideoFrame>, String> {
        Ok(Vec::new())
    }

    fn reset(&mut self) {
        self.frames_decoded = 0;
    }

    fn close(&mut self) {
        self.initialized = false;
    }
}

/// HTML5 <video> element state
pub struct VideoElement {
    pub src: String,
    pub state: MediaState,
    pub current_time: f64,
    pub duration: f64,
    pub volume: f64,
    pub muted: bool,
    pub playback_rate: f64,
    pub loop_enabled: bool,
    pub autoplay: bool,
    pub width: u32,
    pub height: u32,
    pub video_width: u32,
    pub video_height: u32,
    /// Whether to show native controls
    pub controls: bool,
    /// Current video frame for rendering
    pub current_frame: Option<VideoFrame>,
    /// Decoder instance
    decoder: Option<Box<dyn VideoDecoder>>,
    /// Buffered time ranges (start, end) pairs
    pub buffered: Vec<(f64, f64)>,
}

impl VideoElement {
    pub fn new() -> Self {
        VideoElement {
            src: String::new(),
            state: MediaState::Idle,
            current_time: 0.0,
            duration: 0.0,
            volume: 1.0,
            muted: false,
            playback_rate: 1.0,
            loop_enabled: false,
            autoplay: false,
            width: 320,
            height: 240,
            video_width: 0,
            video_height: 0,
            controls: false,
            current_frame: None,
            decoder: None,
            buffered: Vec::new(),
        }
    }

    /// Load a video source
    pub fn load(&mut self, src: &str) -> Result<(), String> {
        self.src = src.to_string();
        self.state = MediaState::Loading;

        // Detect container format from extension
        let container = Self::detect_container(src);

        // TODO: Create demuxer and decoder based on container
        self.state = MediaState::Paused;
        Ok(())
    }

    /// Play the video
    pub fn play(&mut self) {
        if self.state == MediaState::Paused || self.state == MediaState::Idle {
            self.state = MediaState::Playing;
        }
    }

    /// Pause the video
    pub fn pause(&mut self) {
        if self.state == MediaState::Playing {
            self.state = MediaState::Paused;
        }
    }

    /// Seek to a specific time
    pub fn seek(&mut self, time: f64) {
        self.state = MediaState::Seeking;
        self.current_time = time;
        // TODO: Flush decoder and seek in demuxer
        self.state = MediaState::Playing;
    }

    /// Get the current video frame for rendering
    pub fn get_frame(&self) -> Option<&VideoFrame> {
        self.current_frame.as_ref()
    }

    fn detect_container(src: &str) -> ContainerFormat {
        let lower = src.to_lowercase();
        if lower.ends_with(".mp4") || lower.ends_with(".m4v") {
            ContainerFormat::MP4
        } else if lower.ends_with(".webm") {
            ContainerFormat::WebM
        } else if lower.ends_with(".ogv") || lower.ends_with(".ogg") {
            ContainerFormat::Ogg
        } else if lower.ends_with(".mkv") {
            ContainerFormat::MKV
        } else {
            ContainerFormat::MP4 // Default
        }
    }
}

impl Default for VideoElement {
    fn default() -> Self {
        Self::new()
    }
}
