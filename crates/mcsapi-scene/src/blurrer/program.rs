//! The filter's shaders, and the programs they are linked into.

use glow::HasContext as _;

use crate::shader;

const VERTEX: &str = "#version 100
attribute vec2 a_pos;
varying vec2 v_uv;
uniform vec2 u_scale;
void main() {
    v_uv = (a_pos * 0.5 + 0.5) * u_scale;
    gl_Position = vec4(a_pos, 0.0, 1.0);
}";

pub(super) const DOWN: &str = "#version 100
precision mediump float;
varying vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_half;
uniform vec2 u_max;
uniform float u_offset;
vec4 at(vec2 uv) { return texture2D(u_tex, clamp(uv, u_half, u_max)); }
void main() {
    vec2 o = u_half * u_offset;
    vec4 sum = at(v_uv) * 4.0;
    sum += at(v_uv - o);
    sum += at(v_uv + o);
    sum += at(v_uv + vec2(o.x, -o.y));
    sum += at(v_uv - vec2(o.x, -o.y));
    gl_FragColor = sum / 8.0;
}";

pub(super) const UP: &str = "#version 100
precision mediump float;
varying vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_half;
uniform vec2 u_max;
uniform float u_offset;
uniform vec4 u_rect;
uniform float u_radius;
uniform float u_clip;
vec4 at(vec2 uv) { return texture2D(u_tex, clamp(uv, u_half, u_max)); }
void main() {
    vec2 o = u_half * u_offset;
    vec4 sum = at(v_uv + vec2(-o.x * 2.0, 0.0));
    sum += at(v_uv + vec2(-o.x, o.y)) * 2.0;
    sum += at(v_uv + vec2(0.0, o.y * 2.0));
    sum += at(v_uv + vec2(o.x, o.y)) * 2.0;
    sum += at(v_uv + vec2(o.x * 2.0, 0.0));
    sum += at(v_uv + vec2(o.x, -o.y)) * 2.0;
    sum += at(v_uv + vec2(0.0, -o.y * 2.0));
    sum += at(v_uv + vec2(-o.x, -o.y)) * 2.0;
    vec4 color = vec4((sum / 12.0).rgb, 1.0);
    float alpha = 1.0;
    if (u_clip > 0.5) {
        vec2 center = u_rect.xy + u_rect.zw * 0.5;
        vec2 q = abs(gl_FragCoord.xy - center) - (u_rect.zw * 0.5 - vec2(u_radius));
        float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - u_radius;
        alpha = clamp(0.5 - d, 0.0, 1.0);
    }
    gl_FragColor = color * alpha;
}";

/// The last pass where the processor draws: the half-size level, doubled by
/// the texture unit's bilinear filter, with one tap a pixel in place of
/// eight. What it shows is a blur already half a pass past what the eye
/// separates from the eight-tap one.
pub(super) const LAST: &str = "#version 100
precision mediump float;
varying vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_half;
uniform vec2 u_max;
uniform vec4 u_rect;
uniform float u_radius;
void main() {
    vec4 color = vec4(texture2D(u_tex, clamp(v_uv, u_half, u_max)).rgb, 1.0);
    vec2 center = u_rect.xy + u_rect.zw * 0.5;
    vec2 q = abs(gl_FragCoord.xy - center) - (u_rect.zw * 0.5 - vec2(u_radius));
    float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - u_radius;
    gl_FragColor = color * clamp(0.5 - d, 0.0, 1.0);
}";

/// The first pass where the processor draws: a quarter of the size at once.
/// Each of the four taps sits on the corner between four pixels, where the
/// bilinear filter averages them, so together they take in a 4 by 4 box.
pub(super) const DOWN4: &str = "#version 100
precision mediump float;
varying vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_half;
uniform vec2 u_max;
vec4 at(vec2 uv) { return texture2D(u_tex, clamp(uv, u_half, u_max)); }
void main() {
    vec2 o = u_half * 2.0;
    vec4 sum = at(v_uv - o);
    sum += at(v_uv + o);
    sum += at(v_uv + vec2(o.x, -o.y));
    sum += at(v_uv - vec2(o.x, -o.y));
    gl_FragColor = sum / 4.0;
}";

/// [`LAST`] for a region with square corners: the picture as it is.
pub(super) const PLAIN: &str = "#version 100
precision mediump float;
varying vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_half;
uniform vec2 u_max;
void main() {
    gl_FragColor = vec4(texture2D(u_tex, clamp(v_uv, u_half, u_max)).rgb, 1.0);
}";

pub(super) struct Program {
    pub(super) linked: glow::Program,
    pub(super) scale: Option<glow::UniformLocation>,
    pub(super) half: Option<glow::UniformLocation>,
    pub(super) max: Option<glow::UniformLocation>,
    pub(super) offset: Option<glow::UniformLocation>,
    pub(super) rect: Option<glow::UniformLocation>,
    pub(super) radius: Option<glow::UniformLocation>,
    pub(super) clip: Option<glow::UniformLocation>,
}

impl Program {
    /// # Safety
    ///
    /// A GL context must be current.
    pub(super) unsafe fn new(gl: &glow::Context, fragment: &str) -> Result<Self, String> {
        // SAFETY: the caller guarantees a current context.
        unsafe {
            let program = shader::link(gl, VERTEX, fragment, &["a_pos"])?;
            let at = |name| gl.get_uniform_location(program, name);
            Ok(Self {
                scale: at("u_scale"),
                half: at("u_half"),
                max: at("u_max"),
                offset: at("u_offset"),
                rect: at("u_rect"),
                radius: at("u_radius"),
                clip: at("u_clip"),
                linked: program,
            })
        }
    }
}
