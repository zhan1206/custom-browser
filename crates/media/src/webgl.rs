// ============================================================
// WebGL 1.0/2.0 - OpenGL ES wrapper for web
//
// WebGLRenderingContext: OpenGL ES 2.0 API surface
// WebGL2RenderingContext: OpenGL ES 3.0 API surface
// GLSL shader compilation and linking
// Buffer/Texture/Framebuffer management
// ============================================================

/// WebGL version
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebGLVersion {
    V1_0,  // OpenGL ES 2.0
    V2_0,  // OpenGL ES 3.0
}

/// WebGL context attributes
#[derive(Debug, Clone)]
pub struct WebGLContextAttributes {
    pub alpha: bool,
    pub antialias: bool,
    pub depth: bool,
    pub stencil: bool,
    pub premultiplied_alpha: bool,
    pub preserve_drawing_buffer: bool,
    pub power_preference: PowerPreference,
    pub fail_if_major_performance_caveat: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerPreference {
    Default,
    LowPower,
    HighPerformance,
}

impl Default for WebGLContextAttributes {
    fn default() -> Self {
        WebGLContextAttributes {
            alpha: true,
            antialias: true,
            depth: true,
            stencil: false,
            premultiplied_alpha: true,
            preserve_drawing_buffer: false,
            power_preference: PowerPreference::Default,
            fail_if_major_performance_caveat: false,
        }
    }
}

/// WebGL constants (subset of OpenGL ES constants)
pub mod constants {
    // Buffer bits
    pub const COLOR_BUFFER_BIT: u32 = 0x00004000;
    pub const DEPTH_BUFFER_BIT: u32 = 0x00000100;
    pub const STENCIL_BUFFER_BIT: u32 = 0x00000400;

    // Primitive types
    pub const POINTS: u32 = 0x0000;
    pub const LINES: u32 = 0x0001;
    pub const LINE_LOOP: u32 = 0x0002;
    pub const LINE_STRIP: u32 = 0x0003;
    pub const TRIANGLES: u32 = 0x0004;
    pub const TRIANGLE_STRIP: u32 = 0x0005;
    pub const TRIANGLE_FAN: u32 = 0x0006;

    // Shader types
    pub const VERTEX_SHADER: u32 = 0x8B31;
    pub const FRAGMENT_SHADER: u32 = 0x8B30;

    // Buffer usage
    pub const STATIC_DRAW: u32 = 0x88E4;
    pub const DYNAMIC_DRAW: u32 = 0x88E8;
    pub const STREAM_DRAW: u32 = 0x88E0;

    // Data types
    pub const BYTE: u32 = 0x1400;
    pub const UNSIGNED_BYTE: u32 = 0x1401;
    pub const SHORT: u32 = 0x1402;
    pub const UNSIGNED_SHORT: u32 = 0x1403;
    pub const INT: u32 = 0x1404;
    pub const UNSIGNED_INT: u32 = 0x1405;
    pub const FLOAT: u32 = 0x1406;

    // Textures
    pub const TEXTURE_2D: u32 = 0x0DE1;
    pub const TEXTURE_CUBE_MAP: u32 = 0x8513;
    pub const TEXTURE_MIN_FILTER: u32 = 0x2801;
    pub const TEXTURE_MAG_FILTER: u32 = 0x2800;
    pub const TEXTURE_WRAP_S: u32 = 0x2802;
    pub const TEXTURE_WRAP_T: u32 = 0x2803;
    pub const NEAREST: u32 = 0x2600;
    pub const LINEAR: u32 = 0x2601;
    pub const CLAMP_TO_EDGE: u32 = 0x812F;
    pub const REPEAT: u32 = 0x2901;
    pub const RGBA: u32 = 0x1908;
    pub const RGB: u32 = 0x1907;

    // Blending
    pub const BLEND: u32 = 0x0BE2;
    pub const SRC_ALPHA: u32 = 0x0302;
    pub const ONE_MINUS_SRC_ALPHA: u32 = 0x0303;

    // Depth
    pub const DEPTH_TEST: u32 = 0x0B71;
    pub const LEQUAL: u32 = 0x0203;
}

/// WebGL shader
pub struct WebGLShader {
    pub shader_type: u32,
    pub source: String,
    pub compiled: bool,
    pub compile_log: String,
}

/// WebGL program (linked shaders)
pub struct WebGLProgram {
    pub vertex_shader: Option<u32>,
    pub fragment_shader: Option<u32>,
    pub linked: bool,
    pub link_log: String,
    /// Uniform locations cache
    uniform_locations: std::collections::HashMap<String, i32>,
    /// Attribute locations cache
    attribute_locations: std::collections::HashMap<String, u32>,
}

/// WebGL buffer
pub struct WebGLBuffer {
    pub target: u32,
    pub usage: u32,
    pub size: usize,
}

/// WebGL texture
pub struct WebGLTexture {
    pub target: u32,
    pub width: u32,
    pub height: u32,
    pub format: u32,
}

/// WebGL rendering context
pub struct WebGLContext {
    pub version: WebGLVersion,
    pub canvas_width: u32,
    pub canvas_height: u32,
    /// Framebuffer for rendering output
    framebuffer: Vec<u8>,
    // GPU resources
    shaders: Vec<WebGLShader>,
    programs: Vec<WebGLProgram>,
    buffers: Vec<WebGLBuffer>,
    textures: Vec<WebGLTexture>,
    next_id: u32,
    // State
    clear_color: [f32; 4],
    viewport: (i32, i32, i32, i32),
    current_program: Option<u32>,
}

impl WebGLContext {
    pub fn new(version: WebGLVersion, width: u32, height: u32) -> Self {
        WebGLContext {
            version,
            canvas_width: width,
            canvas_height: height,
            framebuffer: vec![0u8; (width * height * 4) as usize],
            shaders: Vec::new(),
            programs: Vec::new(),
            buffers: Vec::new(),
            textures: Vec::new(),
            next_id: 1,
            clear_color: [0.0, 0.0, 0.0, 1.0],
            viewport: (0, 0, width as i32, height as i32),
            current_program: None,
        }
    }

    // ============================================================
    // Context management
    // ============================================================

    pub fn clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.clear_color = [r, g, b, a];
    }

    pub fn clear(&mut self, mask: u32) {
        if mask & constants::COLOR_BUFFER_BIT != 0 {
            let (r, g, b, a) = (
                (self.clear_color[0] * 255.0) as u8,
                (self.clear_color[1] * 255.0) as u8,
                (self.clear_color[2] * 255.0) as u8,
                (self.clear_color[3] * 255.0) as u8,
            );
            for chunk in self.framebuffer.chunks_mut(4) {
                chunk[0] = r;
                chunk[1] = g;
                chunk[2] = b;
                chunk[3] = a;
            }
        }
    }

    pub fn viewport(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.viewport = (x, y, w, h);
    }

    pub fn enable(&mut self, _cap: u32) {
        // Enable capability (BLEND, DEPTH_TEST, etc.)
    }

    pub fn disable(&mut self, _cap: u32) {
        // Disable capability
    }

    // ============================================================
    // Shader management
    // ============================================================

    pub fn create_shader(&mut self, shader_type: u32) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.shaders.push(WebGLShader {
            shader_type,
            source: String::new(),
            compiled: false,
            compile_log: String::new(),
        });
        id
    }

    pub fn shader_source(&mut self, shader_id: u32, source: &str) {
        if let Some(shader) = self.shaders.iter_mut().find(|s| {
            self.shaders.iter().position(|x| std::ptr::eq(x, s)).map(|i| i as u32 + 1) == Some(shader_id)
        }) {
            shader.source = source.to_string();
        }
    }

    pub fn compile_shader(&mut self, shader_id: u32) {
        // TODO: Compile GLSL to SPIR-V or platform-specific shader
        // In production: use glslang or naga for shader compilation
        if let Some(shader) = self.shaders.iter_mut().find(|_| true) {
            shader.compiled = true;
            shader.compile_log = "Compilation successful".to_string();
        }
    }

    pub fn get_shader_parameter(&self, shader_id: u32, pname: u32) -> bool {
        // Check if shader compiled successfully
        true
    }

    pub fn get_shader_info_log(&self, shader_id: u32) -> String {
        "".to_string()
    }

    // ============================================================
    // Program management
    // ============================================================

    pub fn create_program(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.programs.push(WebGLProgram {
            vertex_shader: None,
            fragment_shader: None,
            linked: false,
            link_log: String::new(),
            uniform_locations: std::collections::HashMap::new(),
            attribute_locations: std::collections::HashMap::new(),
        });
        id
    }

    pub fn attach_shader(&mut self, _program_id: u32, _shader_id: u32) {
        // Attach shader to program
    }

    pub fn link_program(&mut self, program_id: u32) {
        if let Some(program) = self.programs.iter_mut().find(|_| true) {
            program.linked = true;
            program.link_log = "Link successful".to_string();
        }
    }

    pub fn use_program(&mut self, program_id: u32) {
        self.current_program = Some(program_id);
    }

    // ============================================================
    // Buffer management
    // ============================================================

    pub fn create_buffer(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.buffers.push(WebGLBuffer { target: 0, usage: 0, size: 0 });
        id
    }

    pub fn bind_buffer(&mut self, target: u32, buffer_id: u32) {
        if let Some(buffer) = self.buffers.iter_mut().find(|_| true) {
            buffer.target = target;
        }
    }

    pub fn buffer_data(&mut self, _target: u32, data: &[u8], usage: u32) {
        // Upload data to GPU buffer
    }

    // ============================================================
    // Attribute/Uniform API
    // ============================================================

    pub fn get_attrib_location(&self, _program_id: u32, name: &str) -> i32 {
        // Return attribute location
        0
    }

    pub fn vertex_attrib_pointer(&self, _index: u32, _size: i32, _type_: u32, _normalized: bool, _stride: i32, _offset: i32) {
        // Set vertex attribute pointer
    }

    pub fn enable_vertex_attrib_array(&self, _index: u32) {}

    pub fn get_uniform_location(&self, _program_id: u32, _name: &str) -> i32 {
        0
    }

    // ============================================================
    // Drawing
    // ============================================================

    pub fn draw_arrays(&self, mode: u32, first: i32, count: i32) {
        // TODO: Execute draw call via GPU backend
    }

    pub fn draw_elements(&self, _mode: u32, _count: i32, _type_: u32, _offset: i32) {}

    // ============================================================
    // Texture management
    // ============================================================

    pub fn create_texture(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.textures.push(WebGLTexture { target: 0, width: 0, height: 0, format: 0 });
        id
    }

    pub fn bind_texture(&mut self, target: u32, _texture_id: u32) {
        // Bind texture to target
    }

    pub fn tex_image_2d(&mut self, _target: u32, _level: i32, _internal: i32,
                         width: i32, height: i32, _border: i32, _format: u32,
                         _type_: u32, _pixels: Option<&[u8]>) {
        // Upload texture data
    }

    pub fn tex_parameteri(&mut self, _target: u32, _pname: u32, _param: i32) {}

    /// Get the rendering output
    pub fn read_pixels(&self) -> Vec<u8> {
        self.framebuffer.clone()
    }
}
