// ============================================================
// Audio Pipeline - Decoder → Mixer → Output
//
// Audio codecs: AAC, MP3, Opus, Vorbis, FLAC, PCM
// FFmpeg abstraction for decoding
// Web Audio API: AudioContext, OscillatorNode, GainNode, etc.
// ============================================================

use crate::AudioCodec;
use std::collections::HashMap;

/// Audio sample format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleFormat {
    U8,    // Unsigned 8-bit
    S16,   // Signed 16-bit
    S32,   // Signed 32-bit
    F32,   // 32-bit float
    F64,   // 64-bit float
}

/// Audio buffer of decoded samples
#[derive(Debug, Clone)]
pub struct AudioBuffer {
    pub sample_rate: u32,
    pub channels: u8,
    pub format: SampleFormat,
    pub samples: Vec<f32>, // Normalized to f32 [-1.0, 1.0]
    pub duration_secs: f64,
}

/// Audio decoder trait
pub trait AudioDecoder: Send {
    fn init(&mut self, codec: AudioCodec, sample_rate: u32, channels: u8) -> Result<(), String>;
    fn decode(&mut self, encoded_data: &[u8]) -> Result<Vec<AudioBuffer>, String>;
    fn flush(&mut self) -> Result<Vec<AudioBuffer>, String>;
    fn reset(&mut self);
}

/// FFmpeg-based audio decoder
pub struct FFmpegAudioDecoder {
    initialized: bool,
    codec: Option<AudioCodec>,
    total_samples_decoded: u64,
}

impl FFmpegAudioDecoder {
    pub fn new() -> Self {
        FFmpegAudioDecoder {
            initialized: false,
            codec: None,
            total_samples_decoded: 0,
        }
    }
}

impl AudioDecoder for FFmpegAudioDecoder {
    fn init(&mut self, codec: AudioCodec, _sample_rate: u32, _channels: u8) -> Result<(), String> {
        self.codec = Some(codec);
        self.initialized = true;
        Ok(())
    }

    fn decode(&mut self, _encoded_data: &[u8]) -> Result<Vec<AudioBuffer>, String> {
        if !self.initialized {
            return Err("Audio decoder not initialized".to_string());
        }
        // TODO: FFmpeg audio decoding
        self.total_samples_decoded += 1;
        Ok(Vec::new())
    }

    fn flush(&mut self) -> Result<Vec<AudioBuffer>, String> { Ok(Vec::new()) }
    fn reset(&mut self) { self.total_samples_decoded = 0; }
}

/// HTML5 <audio> element state
pub struct AudioElement {
    pub src: String,
    pub volume: f64,
    pub muted: bool,
    pub playback_rate: f64,
    pub loop_enabled: bool,
    pub autoplay: bool,
    pub current_time: f64,
    pub duration: f64,
    pub is_playing: bool,
}

impl AudioElement {
    pub fn new() -> Self {
        AudioElement {
            src: String::new(),
            volume: 1.0,
            muted: false,
            playback_rate: 1.0,
            loop_enabled: false,
            autoplay: false,
            current_time: 0.0,
            duration: 0.0,
            is_playing: false,
        }
    }
}

// ============================================================
// Web Audio API
// ============================================================

/// Audio node types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioNodeType {
    Oscillator,
    Gain,
    BiquadFilter,
    Delay,
    Convolver,
    Analyser,
    StereoPanner,
    AudioBufferSource,
    MediaElementSource,
    Destination,
}

/// Oscillator waveform types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OscillatorType {
    Sine,
    Square,
    Sawtooth,
    Triangle,
    Custom,
}

/// Web Audio API context
pub struct AudioContext {
    pub sample_rate: u32,
    pub destination: AudioNode,
    pub current_time: f64,
    pub state: AudioContextState,
    nodes: Vec<AudioNode>,
    next_node_id: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioContextState {
    Suspended,
    Running,
    Closed,
}

/// Audio node in the processing graph
pub struct AudioNode {
    pub id: u64,
    pub node_type: AudioNodeType,
    pub inputs: Vec<u64>,
    pub outputs: Vec<u64>,
    // Node-specific parameters
    pub frequency: f64,
    pub gain: f64,
    pub detune: f64,
    pub oscillator_type: OscillatorType,
}

impl AudioContext {
    pub fn new() -> Self {
        AudioContext {
            sample_rate: 44100,
            destination: AudioNode {
                id: 0,
                node_type: AudioNodeType::Destination,
                inputs: Vec::new(),
                outputs: Vec::new(),
                frequency: 0.0,
                gain: 1.0,
                detune: 0.0,
                oscillator_type: OscillatorType::Sine,
            },
            current_time: 0.0,
            state: AudioContextState::Suspended,
            nodes: Vec::new(),
            next_node_id: 1,
        }
    }

    /// Create an oscillator node
    pub fn create_oscillator(&mut self) -> u64 {
        let id = self.next_node_id;
        self.next_node_id += 1;
        self.nodes.push(AudioNode {
            id,
            node_type: AudioNodeType::Oscillator,
            inputs: Vec::new(),
            outputs: Vec::new(),
            frequency: 440.0, // A4
            gain: 1.0,
            detune: 0.0,
            oscillator_type: OscillatorType::Sine,
        });
        id
    }

    /// Create a gain node
    pub fn create_gain(&mut self) -> u64 {
        let id = self.next_node_id;
        self.next_node_id += 1;
        self.nodes.push(AudioNode {
            id,
            node_type: AudioNodeType::Gain,
            inputs: Vec::new(),
            outputs: Vec::new(),
            frequency: 0.0,
            gain: 1.0,
            detune: 0.0,
            oscillator_type: OscillatorType::Sine,
        });
        id
    }

    /// Connect two nodes
    pub fn connect(&mut self, source_id: u64, dest_id: u64) {
        if let Some(source) = self.nodes.iter_mut().find(|n| n.id == source_id) {
            source.outputs.push(dest_id);
        }
        if dest_id == 0 {
            // Connecting to destination
        } else if let Some(dest) = self.nodes.iter_mut().find(|n| n.id == dest_id) {
            dest.inputs.push(source_id);
        }
    }

    /// Resume audio context
    pub fn resume(&mut self) {
        self.state = AudioContextState::Running;
    }

    /// Suspend audio context
    pub fn suspend(&mut self) {
        self.state = AudioContextState::Suspended;
    }
}

impl Default for AudioContext {
    fn default() -> Self {
        Self::new()
    }
}
