//! Creation of multisampled textures.
//!
//! glium creates them with `glTexStorage2DMultisample` whenever the driver has
//! `GL_ARB_texture_storage`. macOS has the extension but not that function, so glium panics there.
//! glium also does not report a sample count the driver rejects, which leaves every frame empty.

use crate::{Result, gpu::TEXTURE_FORMAT};
use glium::{
    backend::Facade,
    texture::{Dimensions, MipmapsOption, texture2d_multisample::Texture2dMultisample},
};
use std::{
    mem::transmute,
    os::raw::{c_int, c_uint, c_void},
};

const NO_ERROR: c_uint = 0;
const RGBA32F: c_uint = 0x8814;
const TEXTURE_2D_MULTISAMPLE: c_uint = 0x9100;
const TEXTURE_BINDING_2D_MULTISAMPLE: c_uint = 0x9104;
const MAX_COLOR_TEXTURE_SAMPLES: c_uint = 0x910E;
const TRUE: u8 = 1;

/// The OpenGL 3.2 functions needed to create multisampled textures.
#[derive(Copy, Clone)]
pub struct MultisampleFns {
    gen_textures: unsafe extern "system" fn(c_int, *mut c_uint),
    delete_textures: unsafe extern "system" fn(c_int, *const c_uint),
    bind_texture: unsafe extern "system" fn(c_uint, c_uint),
    get_integer: unsafe extern "system" fn(c_uint, *mut c_int),
    get_error: unsafe extern "system" fn() -> c_uint,
    tex_image_2d_multisample: unsafe extern "system" fn(c_uint, c_int, c_uint, c_int, c_int, u8),
}

impl MultisampleFns {
    /// Loads the functions. The context that `load` belongs to must be current.
    #[expect(
        clippy::missing_transmute_annotations,
        reason = "the fields above state the types"
    )]
    pub fn load(load: impl Fn(&str) -> *const c_void) -> Result<Self> {
        let get = |name: &str| {
            let function = load(name);
            if function.is_null() {
                Err(failure::format_err!("OpenGL function {} is missing", name))
            } else {
                Ok(function)
            }
        };

        // Safe because the types above are the signatures in the OpenGL specification.
        unsafe {
            Ok(Self {
                gen_textures: transmute(get("glGenTextures")?),
                delete_textures: transmute(get("glDeleteTextures")?),
                bind_texture: transmute(get("glBindTexture")?),
                get_integer: transmute(get("glGetIntegerv")?),
                get_error: transmute(get("glGetError")?),
                tex_image_2d_multisample: transmute(get("glTexImage2DMultisample")?),
            })
        }
    }

    /// Builds a texture with as many samples as the driver accepts, up to `max_samples`.
    pub fn build_texture<F: Facade + ?Sized>(
        self,
        facade: &F,
        width: u32,
        height: u32,
        max_samples: u32,
    ) -> Result<Texture2dMultisample> {
        // Safe because glium makes the context current, and its texture binding is restored.
        let created = unsafe {
            facade
                .get_context()
                .exec_in_context(move || self.create(width as c_int, height as c_int, max_samples))
        };
        let (id, samples) = created.map_err(|error| {
            failure::format_err!(
                "Failed to create a {}x{} multisampled texture; OpenGL error: {:#x}",
                width,
                height,
                error
            )
        })?;

        // Safe because the texture was just created with these properties, and glium now owns it.
        Ok(unsafe {
            Texture2dMultisample::from_id(
                facade,
                TEXTURE_FORMAT,
                id,
                /*owned=*/ true,
                MipmapsOption::NoMipmap,
                Dimensions::Texture2dMultisample {
                    width,
                    height,
                    samples,
                },
            )
        })
    }

    /// Returns the texture and its sample count, or the last OpenGL error.
    unsafe fn create(
        self,
        width: c_int,
        height: c_int,
        max_samples: u32,
    ) -> std::result::Result<(c_uint, u32), c_uint> {
        unsafe {
            let (mut previous, mut supported, mut id) = (0, 0, 0);
            (self.get_integer)(TEXTURE_BINDING_2D_MULTISAMPLE, &mut previous);
            (self.get_integer)(MAX_COLOR_TEXTURE_SAMPLES, &mut supported);
            (self.gen_textures)(1, &mut id);
            (self.bind_texture)(TEXTURE_2D_MULTISAMPLE, id);
            // Drop an earlier error, so that it is not blamed on the texture.
            (self.get_error)();

            // A format may support fewer samples than the general limit, so try lower counts too.
            let mut samples = max_samples.min(supported.max(1) as u32);
            let result = loop {
                (self.tex_image_2d_multisample)(
                    TEXTURE_2D_MULTISAMPLE,
                    samples as c_int,
                    RGBA32F,
                    width,
                    height,
                    TRUE,
                );
                match (self.get_error)() {
                    NO_ERROR => break Ok((id, samples)),
                    error if samples == 1 => break Err(error),
                    _ => samples /= 2,
                }
            };

            (self.bind_texture)(TEXTURE_2D_MULTISAMPLE, previous as c_uint);
            if result.is_err() {
                (self.delete_textures)(1, &id);
            }
            result
        }
    }
}
