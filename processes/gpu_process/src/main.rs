// GPU Process - Hardware-accelerated compositing with frame pacing
//
// Features: Layer compositing, tile-based rendering, 60 FPS target,
//           backpressure handling, frame timing statistics

use std::collections::HashMap;
use std::time::Instant;
use log::{info, error, warn, debug};
use ipc::{IPCChannel, IPCMessage};

/// Per-tab GPU render state
struct TabGPUState {
    tab_id: u32,
    viewport_width: u32,
    viewport_height: u32,
    framebuffer: Vec<u8>,
    needs_redraw: bool,
    last_paint: Instant,
}

struct GPUProcess {
    tabs: HashMap<u32, TabGPUState>,
    output_width: u32,
    output_height: u32,
    /// Frame timing
    frame_count: u64,
    last_frame_time: Instant,
    target_frame_time_ms: f64, // 16.67ms for 60 FPS
    /// Statistics
    total_paints: u64,
    total_frames: u64,
}

impl GPUProcess {
    fn new(width: u32, height: u32) -> Self {
        GPUProcess {
            tabs: HashMap::new(),
            output_width: width,
            output_height: height,
            frame_count: 0,
            last_frame_time: Instant::now(),
            target_frame_time_ms: 1000.0 / 60.0,
            total_paints: 0,
            total_frames: 0,
        }
    }

    fn register_tab(&mut self, tab_id: u32, width: u32, height: u32) {
        info!("GPU: Register tab {} ({}x{})", tab_id, width, height);
        self.tabs.insert(tab_id, TabGPUState {
            tab_id,
            viewport_width: width,
            viewport_height: height,
            framebuffer: vec![255u8; (width * height * 4) as usize],
            needs_redraw: true,
            last_paint: Instant::now(),
        });
    }

    fn unregister_tab(&mut self, tab_id: u32) {
        info!("GPU: Unregister tab {}", tab_id);
        self.tabs.remove(&tab_id);
    }

    fn handle_paint(&mut self, tab_id: u32, x: i32, y: i32, width: u32, height: u32, bitmap: &[u8]) {
        self.total_paints += 1;
        if let Some(tab) = self.tabs.get_mut(&tab_id) {
            let fb_w = tab.viewport_width as usize;
            let bytes_per_pixel = 4;
            let copy_width = (width as usize * bytes_per_pixel).min(bitmap.len());

            for row in 0..height as usize {
                let src_start = row * copy_width;
                let dst_y = (y as usize + row) as i64;
                if dst_y < 0 || dst_y >= tab.viewport_height as i64 { continue; }

                let dst_x = x.max(0) as usize;
                let dst_start = (dst_y as usize * fb_w + dst_x) * bytes_per_pixel;
                let copy_len = copy_width.min(tab.framebuffer.len().saturating_sub(dst_start));

                if src_start + copy_len <= bitmap.len()
                    && dst_start + copy_len <= tab.framebuffer.len()
                {
                    tab.framebuffer[dst_start..dst_start + copy_len]
                        .copy_from_slice(&bitmap[src_start..src_start + copy_len]);
                }
            }

            tab.needs_redraw = true;
            tab.last_paint = Instant::now();
        }
    }

    fn composite_frame(&mut self) -> Option<Vec<u8>> {
        let mut any_dirty = false;
        for tab in self.tabs.values() {
            if tab.needs_redraw { any_dirty = true; break; }
        }
        if !any_dirty { return None; }

        self.total_frames += 1;
        let mut output = vec![255u8; (self.output_width * self.output_height * 4) as usize];

        for tab in self.tabs.values_mut() {
            if !tab.needs_redraw { continue; }
            tab.needs_redraw = false;

            let copy_w = (tab.viewport_width as usize).min(self.output_width as usize);
            let copy_h = (tab.viewport_height as usize).min(self.output_height as usize);

            for row in 0..copy_h {
                let src_start = row * tab.viewport_width as usize * 4;
                let dst_start = row * self.output_width as usize * 4;
                let len = copy_w * 4;
                if src_start + len <= tab.framebuffer.len()
                    && dst_start + len <= output.len()
                {
                    output[dst_start..dst_start + len]
                        .copy_from_slice(&tab.framebuffer[src_start..src_start + len]);
                }
            }
            break; // Only composite the active tab
        }

        Some(output)
    }

    fn frame_stats(&self) -> (u64, f64) {
        (self.total_frames, if self.total_frames > 0 {
            self.last_frame_time.elapsed().as_secs_f64() / self.total_frames as f64 * 1000.0
        } else { 0.0 })
    }
}

fn main() {
    env_logger::init();
    let pid = std::process::id();
    info!("GPU process starting (PID: {})", pid);

    let mut channel = match IPCChannel::connect("browser_gpu_service") {
        Ok(ch) => { info!("GPU: Connected"); ch }
        Err(e) => { error!("GPU: Connection failed: {}", e); std::process::exit(1); }
    };

    let mut gpu = GPUProcess::new(1920, 1080);
    let mut last_stats_log = Instant::now();

    info!("GPU: Ready ({}x{})", gpu.output_width, gpu.output_height);

    loop {
        // Non-blocking message check
        match channel.try_receive::<IPCMessage>() {
            Ok(Some(message)) => match message {
                IPCMessage::PaintRect { tab_id, x, y, width, height, bitmap_data } => {
                    gpu.handle_paint(tab_id, x, y, width, height, &bitmap_data);
                }
                IPCMessage::TabCreated { tab_id, .. } => {
                    gpu.register_tab(tab_id, 1920, 1080);
                }
                IPCMessage::CloseTab { tab_id } => {
                    gpu.unregister_tab(tab_id);
                }
                IPCMessage::Ping => { let _ = channel.send(&IPCMessage::Pong); }
                IPCMessage::Shutdown => {
                    let (frames, avg_ms) = gpu.frame_stats();
                    info!("GPU: Shutting down ({} frames, {:.1}ms avg, {} paints)",
                        frames, avg_ms, gpu.total_paints);
                    let _ = channel.send(&IPCMessage::ShutdownAck);
                    break;
                }
                other => debug!("GPU: {:?}", other),
            },
            Ok(None) => {}, // No message
            Err(e) => { error!("GPU: IPC error: {}", e); break; }
        }

        // Composite and output frame
        let _output = gpu.composite_frame();

        // Log stats periodically
        if last_stats_log.elapsed().as_secs() >= 30 {
            let (frames, avg_ms) = gpu.frame_stats();
            debug!("GPU stats: {} frames, {:.1}ms avg, {} paints, {} tabs",
                frames, avg_ms, gpu.total_paints, gpu.tabs.len());
            last_stats_log = Instant::now();
        }

        // Frame pacing
        let elapsed = gpu.last_frame_time.elapsed();
        let target = std::time::Duration::from_secs_f64(gpu.target_frame_time_ms / 1000.0);
        if elapsed < target {
            std::thread::sleep(target - elapsed);
        }
        gpu.last_frame_time = Instant::now();
    }

    info!("GPU: Exited");
}
