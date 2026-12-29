//! Fragment shader API.

use crate::{
    Result,
    glsl::Source,
    gpu::{Gpu, Program, Shader},
    uniforms::OwnedUniforms,
};
use std::{path::Path, rc::Rc};

/// A dynamically reloaded GLSL program.
pub struct ShaderProgram {
    source: Source,
    gpu: Gpu,
    /// The last program that worked.
    program: Option<Rc<Program>>,
    last_shader: Shader,
    /// The last error that `bind` has printed.
    printed: Option<String>,
}

impl ShaderProgram {
    /// Creates a dynamically reloaded glsl program from the given path.
    pub fn new(gpu: &Gpu, glsl: impl AsRef<Path>) -> Result<Self> {
        let include_paths: [String; 0] = [];
        Self::new_with_include_paths(gpu, glsl, &include_paths)
    }

    /// Creates a new dynamically reloaded glsl program from the given path, searching the given
    /// directories for `#include` paths.
    pub fn new_with_include_paths<S: AsRef<Path>>(
        gpu: &Gpu,
        glsl: impl AsRef<Path>,
        include_directories: &[S],
    ) -> Result<Self> {
        let folders = include_directories
            .iter()
            .map(|folder| folder.as_ref().to_path_buf())
            .collect();
        Ok(Self {
            gpu: gpu.clone(),
            source: Source::load(glsl.as_ref().to_path_buf(), folders)?,
            last_shader: gpu.default_shader(),
            program: None,
            printed: None,
        })
    }

    /// Create a usable shader by binding uniform values.
    ///
    /// If there is an error, this prints it once and returns the last shader that worked.
    pub fn bind(&mut self, uniforms: impl OwnedUniforms + 'static) -> Shader {
        match self.try_bind(uniforms) {
            Ok(shader) => {
                self.printed = None;
                shader
            }
            Err(e) => {
                let error = format!("Failed to load custom shader; error: {:?}", e);
                if self.printed.as_ref() != Some(&error) {
                    eprintln!("{}", error);
                    self.printed = Some(error);
                }
                self.last_shader.clone()
            }
        }
    }

    pub fn try_bind(&mut self, uniforms: impl OwnedUniforms + 'static) -> Result<Shader> {
        if self.source.has_changed() {
            self.source = self.source.reload()?;
            // After an error, the last program goes on with new values.
            self.program = Some(self.gpu.compile_glsl(self.source.text())?);
        }
        let program = match &self.program {
            Some(program) => program.clone(),
            None => {
                let program = self.gpu.compile_glsl(self.source.text())?;
                self.program.insert(program).clone()
            }
        };
        self.last_shader = self.gpu.build_shader(program, &uniforms)?;
        Ok(self.last_shader.clone())
    }
}
