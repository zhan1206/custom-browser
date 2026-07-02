// ============================================================
// MediaSource Extensions (MSE)
//
// Allows JavaScript to generate media streams for <video>/<audio>.
// Used by adaptive streaming (DASH, HLS) and WebM live streaming.
// ============================================================

use crate::{MediaState, VideoCodec, AudioCodec};
use std::collections::VecDeque;

/// MediaSource object
pub struct MediaSource {
    pub ready_state: MediaSourceReadyState,
    pub duration: f64,
    source_buffers: Vec<SourceBuffer>,
    active_source_buffers: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaSourceReadyState {
    Closed,
    Open,
    Ended,
}

/// SourceBuffer - receives media segments
pub struct SourceBuffer {
    pub mode: AppendMode,
    pub updating: bool,
    /// Buffered time ranges
    buffered: Vec<(f64, f64)>,
    /// Queued segments for appending
    append_queue: VecDeque<Vec<u8>>,
    /// Track buffer (decoded frames)
    track_buffer: Vec<MediaSegment>,
    /// Audio/Video codec info
    audio_codec: Option<AudioCodec>,
    video_codec: Option<VideoCodec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppendMode {
    Segments,
    Sequence,
}

/// A decoded media segment
#[derive(Debug, Clone)]
pub struct MediaSegment {
    pub timestamp: f64,
    pub duration: f64,
    pub data: Vec<u8>,
    pub is_keyframe: bool,
}

impl MediaSource {
    pub fn new() -> Self {
        MediaSource {
            ready_state: MediaSourceReadyState::Closed,
            duration: f64::NAN,
            source_buffers: Vec::new(),
            active_source_buffers: Vec::new(),
        }
    }

    /// Add a source buffer for a specific MIME type
    pub fn add_source_buffer(&mut self, mime_type: &str) -> Result<usize, String> {
        // Parse codec info from MIME type
        // e.g., 'video/mp4; codecs="avc1.42E01E, mp4a.40.2"'
        let buffer = SourceBuffer {
            mode: AppendMode::Segments,
            updating: false,
            buffered: Vec::new(),
            append_queue: VecDeque::new(),
            track_buffer: Vec::new(),
            audio_codec: Some(AudioCodec::AAC),
            video_codec: Some(VideoCodec::H264),
        };
        let idx = self.source_buffers.len();
        self.source_buffers.push(buffer);
        Ok(idx)
    }

    /// Append media data to a source buffer
    pub fn append_buffer(&mut self, buffer_idx: usize, data: &[u8]) -> Result<(), String> {
        if buffer_idx >= self.source_buffers.len() {
            return Err("Invalid source buffer index".to_string());
        }
        self.source_buffers[buffer_idx].append_queue.push_back(data.to_vec());
        Ok(())
    }

    /// End the media stream
    pub fn end_of_stream(&mut self) {
        self.ready_state = MediaSourceReadyState::Ended;
    }
}

impl Default for MediaSource {
    fn default() -> Self {
        Self::new()
    }
}
