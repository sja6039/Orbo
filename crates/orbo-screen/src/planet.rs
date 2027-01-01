//! Draws the planet with OpenGL, which both the PC preview and a small device can run.

use eframe::egui_glow::glow::{self, HasContext as _};
use glam::{EulerRot, Mat3, Vec3};
use orbo_core::surface::{Maps, Texture};

const CAMERA_Z: f32 = 6.0;
const HALF_VIEW_TAN: f32 = 0.363_970_23;
const RING_START: f32 = 1.58;
pub const MAX_MOONS: usize = 6;

/// Everything about one frame, worked out before any drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub position: Vec3,
    pub scale: f32,
    pub tilt: f32,
    pub spin: f32,
    pub sun: Vec3,
    pub sun_color: Vec3,
    pub bump: f32,
    pub ring_width: f32,
    pub ring_lit: (f32, f32),
    pub ring_color: Vec3,
    pub air_color: Vec3,
    pub lava_color: Vec3,
    pub moons: Vec<Moon>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moon {
    pub turn: f32,
    pub radius: f32,
    pub selected: bool,
}

impl Scene {
    fn rotation(&self) -> Mat3 {
        Mat3::from_euler(EulerRot::XYZ, 0.12 + self.tilt * 0.007, 0.0, -0.32)
    }

    fn moon_in_planet_space(&self, moon: &Moon) -> Vec3 {
        let distance = RING_START + self.ring_width + 0.22;
        Vec3::new(moon.turn.cos(), 0.0, moon.turn.sin()) * distance
    }

    /// Where a moon lands on the 800 x 480 screen, or `None` when the planet covers it.
    pub fn moon_on_screen(&self, moon: &Moon) -> Option<(f32, f32)> {
        let offset = self.rotation() * self.moon_in_planet_space(moon) * self.scale;
        if offset.z < 0.0 && offset.truncate().length() < 1.25 * self.scale {
            return None;
        }
        let p = self.position + offset;
        let depth = (CAMERA_Z - p.z) * HALF_VIEW_TAN;
        Some((400.0 + p.x / depth * 240.0, 240.0 - p.y / depth * 240.0))
    }
}

pub struct PlanetPainter {
    program: glow::Program,
    vertices: glow::VertexArray,
    textures: [glow::Texture; 3],
}

impl PlanetPainter {
    pub fn new(gl: &glow::Context) -> Result<Self, String> {
        let version = gl.version();
        let header = match (version.is_embedded, (version.major, version.minor)) {
            (true, _) => "#version 300 es\nprecision highp float;\nprecision highp int;\n",
            (false, v) if v >= (3, 3) => "#version 330 core\n",
            // The open driver for the Car Thing's Mali chip stops at OpenGL 3.1.
            (false, _) => "#version 140\n",
        };
        unsafe {
            let program = gl.create_program()?;
            let sources = [
                (glow::VERTEX_SHADER, include_str!("planet.vert")),
                (glow::FRAGMENT_SHADER, include_str!("planet.frag")),
            ];
            for (kind, source) in sources {
                let shader = gl.create_shader(kind)?;
                gl.shader_source(shader, &format!("{header}{source}"));
                gl.compile_shader(shader);
                if !gl.get_shader_compile_status(shader) {
                    return Err(gl.get_shader_info_log(shader));
                }
                gl.attach_shader(program, shader);
                gl.delete_shader(shader);
            }
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                return Err(gl.get_program_info_log(program));
            }
            let vertices = gl.create_vertex_array()?;
            let textures = [gl.create_texture()?, gl.create_texture()?, gl.create_texture()?];
            Ok(Self { program, vertices, textures })
        }
    }

    pub fn upload(&self, gl: &glow::Context, maps: &Maps) {
        let sets =
            [(&maps.ground, glow::REPEAT), (&maps.extras, glow::REPEAT), (&maps.sky, glow::CLAMP_TO_EDGE)];
        for (texture, (map, wrap)) in self.textures.iter().zip(sets) {
            upload(gl, *texture, map, wrap);
        }
    }

    pub fn paint(&self, gl: &glow::Context, scene: &Scene, height_px: f32) {
        let to_planet = scene.rotation().transpose();
        let eye = to_planet * (Vec3::new(0.0, 0.0, CAMERA_Z) - scene.position) / scene.scale;
        let sun = to_planet * scene.sun.normalize();
        let pixel = CAMERA_Z * HALF_VIEW_TAN / (height_px * scene.scale);
        let moons: Vec<f32> = scene
            .moons
            .iter()
            .take(MAX_MOONS)
            .flat_map(|m| {
                let p = scene.moon_in_planet_space(m);
                [p.x, p.y, p.z, m.radius]
            })
            .collect();
        let selected = scene.moons.iter().position(|m| m.selected).map_or(-1, |i| i as i32);

        unsafe {
            gl.use_program(Some(self.program));
            let at = |name: &str| gl.get_uniform_location(self.program, name);
            let vec3 = |name: &str, v: Vec3| gl.uniform_3_f32(at(name).as_ref(), v.x, v.y, v.z);
            let float = |name: &str, v: f32| gl.uniform_1_f32(at(name).as_ref(), v);
            for (unit, (name, texture)) in ["ground", "extras", "sky"].iter().zip(self.textures).enumerate() {
                gl.active_texture(glow::TEXTURE0 + unit as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(texture));
                gl.uniform_1_i32(at(name).as_ref(), unit as i32);
            }
            gl.uniform_matrix_3_f32_slice(at("to_planet").as_ref(), false, &to_planet.to_cols_array());
            vec3("eye", eye);
            vec3("sun", sun);
            vec3("sun_color", scene.sun_color);
            vec3("ring_color", scene.ring_color);
            vec3("air_color", scene.air_color);
            vec3("lava_color", scene.lava_color);
            float("spin", scene.spin);
            float("bump", scene.bump);
            float("pixel", pixel);
            float("ring_width", scene.ring_width);
            gl.uniform_2_f32(at("ring_lit").as_ref(), scene.ring_lit.0, scene.ring_lit.1);
            if !moons.is_empty() {
                gl.uniform_4_f32_slice(at("moons").as_ref(), &moons);
            }
            gl.uniform_1_i32(at("moon_count").as_ref(), (moons.len() / 4) as i32);
            gl.uniform_1_i32(at("moon_selected").as_ref(), selected);
            gl.disable(glow::BLEND);
            gl.bind_vertex_array(Some(self.vertices));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.enable(glow::BLEND);
            gl.active_texture(glow::TEXTURE0);
        }
    }

    pub fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_program(self.program);
            gl.delete_vertex_array(self.vertices);
            for texture in self.textures {
                gl.delete_texture(texture);
            }
        }
    }
}

fn upload(gl: &glow::Context, texture: glow::Texture, map: &Texture, wrap_x: u32) {
    let options = [
        (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
        (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
        (glow::TEXTURE_WRAP_S, wrap_x),
        (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
    ];
    unsafe {
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        for (name, value) in options {
            gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
        }
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA8 as i32,
            map.width as i32,
            map.height as i32,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(&map.rgba)),
        );
    }
}
