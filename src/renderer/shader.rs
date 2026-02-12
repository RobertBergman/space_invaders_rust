use gl;
use std::ffi::CString;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ShaderError {
    #[error("Failed to compile shader: {0}")]
    Compilation(String),
    #[error("Failed to link program: {0}")]
    Linking(String),
}

pub struct Shader {
    id: u32,
}

impl Shader {
    pub fn new(vertex_src: &str, fragment_src: &str) -> Result<Self, ShaderError> {
        let vertex = Self::compile(gl::VERTEX_SHADER, vertex_src)?;
        let fragment = Self::compile(gl::FRAGMENT_SHADER, fragment_src)?;

        let program = unsafe { gl::CreateProgram() };
        unsafe {
            gl::AttachShader(program, vertex);
            gl::AttachShader(program, fragment);
            gl::LinkProgram(program);
        }

        let success = unsafe {
            let mut s = 0;
            gl::GetProgramiv(program, gl::LINK_STATUS, &mut s);
            s
        };

        if success == 0 {
            let mut len = 0;
            unsafe {
                gl::GetProgramiv(program, gl::INFO_LOG_LENGTH, &mut len);
            }
            let error = Self::get_info_log(program, len, true);
            return Err(ShaderError::Linking(error));
        }

        unsafe {
            gl::DeleteShader(vertex);
            gl::DeleteShader(fragment);
        }

        Ok(Self { id: program })
    }

    fn compile(shader_type: u32, source: &str) -> Result<u32, ShaderError> {
        let shader = unsafe { gl::CreateShader(shader_type) };
        let src = CString::new(source).unwrap();

        unsafe {
            gl::ShaderSource(shader, 1, &src.as_ptr(), std::ptr::null());
            gl::CompileShader(shader);
        }

        let success = unsafe {
            let mut s = 0;
            gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut s);
            s
        };

        if success == 0 {
            let mut len = 0;
            unsafe {
                gl::GetShaderiv(shader, gl::INFO_LOG_LENGTH, &mut len);
            }
            let error = Self::get_info_log(shader, len, false);
            return Err(ShaderError::Compilation(error));
        }

        Ok(shader)
    }

    fn get_info_log(id: u32, len: i32, is_program: bool) -> String {
        let mut buffer = vec![0i8; len as usize + 1];
        unsafe {
            if is_program {
                gl::GetProgramInfoLog(id, len, std::ptr::null_mut(), buffer.as_mut_ptr());
            } else {
                gl::GetShaderInfoLog(id, len, std::ptr::null_mut(), buffer.as_mut_ptr());
            }
        }
        String::from_utf8_lossy(&buffer.into_iter().map(|c| c as u8).collect::<Vec<_>>())
            .into_owned()
    }

    pub fn bind(&self) {
        unsafe {
            gl::UseProgram(self.id);
        }
    }

    pub fn set_mat4(&self, name: &str, value: &glam::Mat4) {
        let cname = CString::new(name).unwrap();
        unsafe {
            let location = gl::GetUniformLocation(self.id, cname.as_ptr());
            gl::UniformMatrix4fv(location, 1, gl::FALSE, value.to_cols_array().as_ptr());
        }
    }

    pub fn set_vec3(&self, name: &str, value: &glam::Vec3) {
        let cname = CString::new(name).unwrap();
        unsafe {
            let location = gl::GetUniformLocation(self.id, cname.as_ptr());
            gl::Uniform3fv(location, 1, value.to_array().as_ptr());
        }
    }

    pub fn set_int(&self, name: &str, value: i32) {
        let cname = CString::new(name).unwrap();
        unsafe {
            let location = gl::GetUniformLocation(self.id, cname.as_ptr());
            gl::Uniform1i(location, value);
        }
    }
}

impl Drop for Shader {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteProgram(self.id);
        }
    }
}
