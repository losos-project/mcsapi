//! Compiling GL programs, and the numbers they are given.

use glow::HasContext as _;

use crate::{Attribute, Current, Error, context::Owner};

/// A vertex and a fragment shader, compiled and linked.
#[derive(Debug)]
pub struct Program {
    name: glow::Program,
    owner: Owner,
}

/// A number, or a few in one, that a program is given from outside. It is
/// for the program it was asked from.
#[derive(Clone, Debug)]
pub struct Uniform {
    /// None where the program does not have it, and then it is not set.
    place: Option<glow::UniformLocation>,
    owner: Owner,
}

/// A uniform and the one to four numbers it is given.
pub type Given<'n> = (&'n Uniform, &'n [f32]);

impl Program {
    /// Compiles and links a program. A vertex of what it draws has
    /// `attributes`, in this order.
    /// # Errors
    /// With what the compiler says, when it refuses a shader or the program.
    pub fn new(
        current: &Current<'_>,
        vertex: &str,
        fragment: &str,
        attributes: &[Attribute],
    ) -> Result<Self, Error> {
        let gl = current.gl()?;
        // SAFETY: the context is current.
        let name = unsafe { gl.create_program() }.map_err(Error::Refused)?;
        let program = Self {
            name,
            owner: current.owner(),
        };
        match program.link(gl, vertex, fragment, attributes) {
            Ok(()) => Ok(program),
            Err(said) => {
                program.delete(current);
                Err(Error::Refused(said))
            }
        }
    }

    fn link(
        &self,
        gl: &glow::Context,
        vertex: &str,
        fragment: &str,
        attributes: &[Attribute],
    ) -> Result<(), String> {
        let name = self.name;
        // SAFETY: `new` checked that the context is current. GL copies the
        // sources, and glow makes room for the logs.
        unsafe {
            for (kind, source) in [
                (glow::VERTEX_SHADER, vertex),
                (glow::FRAGMENT_SHADER, fragment),
            ] {
                let shader = gl.create_shader(kind)?;
                gl.shader_source(shader, source);
                gl.compile_shader(shader);
                gl.attach_shader(name, shader);
                // Marked only: it goes with the program.
                gl.delete_shader(shader);
                if !gl.get_shader_compile_status(shader) {
                    return Err(format!("shader: {}", gl.get_shader_info_log(shader)));
                }
            }
            for (at, attribute) in (0..).zip(attributes) {
                gl.bind_attrib_location(name, at, attribute.name);
            }
            gl.link_program(name);
            if !gl.get_program_link_status(name) {
                return Err(format!("program: {}", gl.get_program_info_log(name)));
            }
        }
        Ok(())
    }

    /// The uniform the shaders call `name`.
    #[must_use]
    pub fn uniform(&self, gl: &Current<'_>, name: &str) -> Uniform {
        let place = gl.gl_for(self.owner).ok().and_then(|gl| {
            // SAFETY: the context is current, and the program is its own.
            unsafe { gl.get_uniform_location(self.name, name) }
        });
        Uniform {
            place,
            owner: self.owner,
        }
    }

    /// Forgets the program.
    pub fn delete(self, gl: &Current<'_>) {
        let Ok(gl) = gl.gl_for(self.owner) else {
            return;
        };
        // SAFETY: the context is current, and the program is its own.
        unsafe { gl.delete_program(self.name) };
    }

    /// Its name, in the context it is of.
    pub(crate) fn name(&self, gl: &Current<'_>) -> Option<glow::Program> {
        (self.owner == gl.owner()).then_some(self.name)
    }
}

impl Current<'_> {
    /// Draws from now on with `program`, given `numbers`, on the first texture
    /// unit, which is the one a program reads that was told of none.
    ///
    /// The caller has checked that the context is current.
    pub(crate) fn use_program(&self, gl: &glow::Context, program: &Program, numbers: &[Given<'_>]) {
        // SAFETY: the context is current, and the program is its own or none.
        unsafe {
            gl.use_program(program.name(self));
            gl.active_texture(glow::TEXTURE0);
        }
        for (uniform, numbers) in numbers {
            if uniform.owner != self.owner() {
                continue;
            }
            let place = uniform.place.as_ref();
            // SAFETY: the context is current. GL refuses a place that this
            // program does not have, or that holds another count of numbers.
            unsafe {
                match **numbers {
                    [x] => gl.uniform_1_f32(place, x),
                    [x, y] => gl.uniform_2_f32(place, x, y),
                    [x, y, z] => gl.uniform_3_f32(place, x, y, z),
                    [x, y, z, w] => gl.uniform_4_f32(place, x, y, z, w),
                    _ => {}
                }
            }
        }
    }
}
