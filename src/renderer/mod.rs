mod shader;
mod texture;

pub use shader::Shader;
pub use texture::Texture;

use glam::Mat4;

const VERTEX_SHADER: &str = r#"#version 330 core
layout (location = 0) in vec2 a_pos;
layout (location = 1) in vec2 a_tex_coord;

out vec2 tex_coord;

uniform mat4 u_projection;
uniform mat4 u_model;

void main() {
    gl_Position = u_projection * u_model * vec4(a_pos, 0.0, 1.0);
    tex_coord = a_tex_coord;
}
"#;

const FRAGMENT_SHADER: &str = r#"#version 330 core
in vec2 tex_coord;
out vec4 frag_color;

uniform sampler2D u_texture;
uniform vec3 u_color;

void main() {
    vec4 tex_color = texture(u_texture, tex_coord);
    frag_color = vec4(u_color * tex_color.rgb, tex_color.a);
}
"#;

pub struct Renderer {
    shader: Shader,
    quad_vao: u32,
    quad_vbo: u32,
}

impl Renderer {
    pub fn new(width: u32, height: u32) -> Self {
        unsafe {
            gl::Enable(gl::BLEND);
            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
            gl::Viewport(0, 0, width as i32, height as i32);
        }

        let shader = Shader::new(VERTEX_SHADER, FRAGMENT_SHADER).expect("Failed to compile shader");

        let (quad_vao, quad_vbo) = Self::init_quad();

        let projection = Mat4::orthographic_lh(0.0, width as f32, 0.0, height as f32, -1.0, 1.0);
        shader.bind();
        shader.set_mat4("u_projection", &projection);
        shader.set_vec3("u_color", &glam::vec3(1.0, 1.0, 1.0));

        Self {
            shader,
            quad_vao,
            quad_vbo,
        }
    }

    fn init_quad() -> (u32, u32) {
        let vertices: [f32; 24] = [
            0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0,
            1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0,
        ];

        let mut vao = 0;
        let mut vbo = 0;

        unsafe {
            gl::GenVertexArrays(1, &mut vao);
            gl::GenBuffers(1, &mut vbo);

            gl::BindVertexArray(vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (vertices.len() * std::mem::size_of::<f32>()) as gl::types::GLsizeiptr,
                vertices.as_ptr() as *const _,
                gl::STATIC_DRAW,
            );

            gl::EnableVertexAttribArray(0);
            gl::VertexAttribPointer(
                0,
                2,
                gl::FLOAT,
                gl::FALSE,
                4 * std::mem::size_of::<f32>() as gl::types::GLsizei,
                std::ptr::null(),
            );

            gl::EnableVertexAttribArray(1);
            gl::VertexAttribPointer(
                1,
                2,
                gl::FLOAT,
                gl::FALSE,
                4 * std::mem::size_of::<f32>() as gl::types::GLsizei,
                (2 * std::mem::size_of::<f32>()) as *const _,
            );

            gl::BindVertexArray(0);
        }

        (vao, vbo)
    }

    pub fn clear(&self) {
        unsafe {
            gl::ClearColor(0.0, 0.0, 0.05, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
        }
    }

    pub fn draw_sprite(&self, texture: &Texture, x: f32, y: f32, scale: f32) {
        self.draw_sprite_colored(texture, x, y, scale, glam::vec3(1.0, 1.0, 1.0))
    }

    pub fn draw_sprite_colored(
        &self,
        texture: &Texture,
        x: f32,
        y: f32,
        scale: f32,
        color: glam::Vec3,
    ) {
        self.draw_sprite_uv_colored(texture, x, y, scale, 0.0, 0.0, 1.0, 1.0, color);
    }

    pub fn draw_sprite_uv(
        &self,
        texture: &Texture,
        x: f32,
        y: f32,
        scale: f32,
        u0: f32,
        v0: f32,
        u1: f32,
        v1: f32,
    ) {
        self.draw_sprite_uv_colored(
            texture,
            x,
            y,
            scale,
            u0,
            v0,
            u1,
            v1,
            glam::vec3(1.0, 1.0, 1.0),
        );
    }

    pub fn draw_sprite_uv_colored(
        &self,
        texture: &Texture,
        x: f32,
        y: f32,
        scale: f32,
        u0: f32,
        v0: f32,
        u1: f32,
        v1: f32,
        color: glam::Vec3,
    ) {
        let tex_w = texture.width() as f32;
        let tex_h = texture.height() as f32;
        let w = tex_w * (u1 - u0) * scale;
        let h = tex_h * (v1 - v0) * scale;

        let vertices: [f32; 24] = [
            0.0, h, u0, v1, w, 0.0, u1, v0, 0.0, 0.0, u0, v0, 0.0, h, u0, v1, w, h, u1, v1, w, 0.0,
            u1, v0,
        ];

        unsafe {
            gl::BindBuffer(gl::ARRAY_BUFFER, self.quad_vbo);
            gl::BufferSubData(
                gl::ARRAY_BUFFER,
                0,
                (vertices.len() * std::mem::size_of::<f32>()) as gl::types::GLsizeiptr,
                vertices.as_ptr() as *const _,
            );

            self.shader.bind();
            self.shader.set_vec3("u_color", &color);
            texture.bind(0);
            self.shader.set_int("u_texture", 0);

            let model = Mat4::from_translation(glam::vec3(x, y, 0.0));
            self.shader.set_mat4("u_model", &model);

            gl::BindVertexArray(self.quad_vao);
            gl::DrawArrays(gl::TRIANGLES, 0, 6);
            gl::BindVertexArray(0);
        }
    }

    pub fn draw_text(&self, font: &crate::resources::Font, text: &str, x: f32, y: f32, scale: f32) {
        let mut cursor_x = x;
        let char_w = font.char_width() * scale;

        let tex_w = font.texture().width() as f32;
        let tex_h = font.texture().height() as f32;
        let char_w_norm = font.char_width() / tex_w;
        let char_h_norm = font.char_height() / tex_h;

        for ch in text.chars() {
            if let Some((u, v)) = font.get_uv(ch) {
                self.draw_sprite_uv(
                    font.texture(),
                    cursor_x,
                    y,
                    scale,
                    u,
                    v,
                    u + char_w_norm,
                    v + char_h_norm,
                );
            }
            cursor_x += char_w;
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &self.quad_vao);
            gl::DeleteBuffers(1, &self.quad_vbo);
        }
    }
}
