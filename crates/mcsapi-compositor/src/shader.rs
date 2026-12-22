//! Compiling GL programs.

use glow::HasContext as _;

/// Compiles and links a program whose attributes are numbered in the order
/// given.
///
/// # Safety
///
/// A GL context must be current.
pub(crate) unsafe fn link(
    gl: &glow::Context,
    vertex: &str,
    fragment: &str,
    attributes: &[&str],
) -> Result<glow::Program, String> {
    // SAFETY: the caller guarantees a current context.
    unsafe {
        let program = gl.create_program()?;
        for (kind, source) in [
            (glow::VERTEX_SHADER, vertex),
            (glow::FRAGMENT_SHADER, fragment),
        ] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(shader, source);
            gl.compile_shader(shader);
            gl.attach_shader(program, shader);
            // Marked only: it goes with the program.
            gl.delete_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                let log = gl.get_shader_info_log(shader);
                gl.delete_program(program);
                return Err(format!("shader: {log}"));
            }
        }
        for (at, name) in (0..).zip(attributes) {
            gl.bind_attrib_location(program, at, name);
        }
        gl.link_program(program);
        if gl.get_program_link_status(program) {
            return Ok(program);
        }
        let log = gl.get_program_info_log(program);
        gl.delete_program(program);
        Err(format!("program: {log}"))
    }
}
