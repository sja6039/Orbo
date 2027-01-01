//! The planet's surface, painted into textures. The formulas match Orbo 0.1.0, so saved planets look the same.

use std::f64::consts::PI;

use crate::look::{Kind, Planet, Rgb};

type Color = [f64; 3];

/// Columns run once around the planet and rows run from the north pole to the south.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Texture {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Maps {
    /// Surface color, with height in alpha.
    pub ground: Texture,
    /// Lava in red, water in green, city lights in blue, clouds in alpha.
    pub extras: Texture,
    /// The colored haze behind the planet.
    pub sky: Texture,
}

fn hash(x: i32, y: i32, z: i32) -> f64 {
    let n = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ z.wrapping_mul(i32::MAX);
    let n = n as u32;
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    f64::from(n ^ (n >> 16)) / 4_294_967_295.0
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn unit(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

fn mix(a: Color, b: Color, t: f64) -> Color {
    std::array::from_fn(|i| lerp(a[i], b[i], t))
}

fn color(c: Rgb) -> Color {
    c.map(f64::from)
}

fn noise(x: f64, y: f64, z: f64) -> f64 {
    let (a, b, c) = (x.floor(), y.floor(), z.floor());
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v, w) = (ease(x - a), ease(y - b), ease(z - c));
    let (a, b, c) = (a as i32, b as i32, c as i32);
    let layer = |c: i32| {
        lerp(lerp(hash(a, b, c), hash(a + 1, b, c), u), lerp(hash(a, b + 1, c), hash(a + 1, b + 1, c), u), v)
    };
    lerp(layer(c), layer(c + 1), w)
}

fn layered(mut x: f64, mut y: f64, mut z: f64, octaves: usize) -> f64 {
    let (mut sum, mut total, mut weight) = (0.0, 0.0, 0.5);
    for _ in 0..octaves {
        sum += weight * noise(x, y, z);
        total += weight;
        weight *= 0.5;
        x = x * 2.03 + 7.0;
        y = y * 2.03 + 3.0;
        z = z * 2.03 + 5.0;
    }
    sum / total
}

struct Point {
    color: Color,
    height: f64,
    lava: f64,
    wet: f64,
    city: f64,
}

fn gas(p: &Planet, [x, y, z]: [f64; 3]) -> Point {
    let (low, mid, high, hot) = (color(p.low), color(p.mid), color(p.high), color(p.hot));
    let offset = f64::from(p.seed) * 1.37;
    let bands = 2.0 + f64::from(p.stripes) * 0.16;
    let swirl = f64::from(p.swirl) / 40.0;

    let warp = layered(x * 2.0 + offset, y * 5.0, z * 2.0, 4) - 0.5;
    let grain = layered(x * 3.0 + warp * 4.0 * swirl, y * (8.0 + bands) + offset, z * 3.0, 4);
    let line = y * bands + warp * swirl * 1.6 + offset;
    let shade =
        unit((0.5 + 0.5 * (line * 1.9).sin() * (line * 0.83 + 1.0).cos()) * 0.8 + (grain - 0.5) * 0.7 + 0.1);
    let base = if shade < 0.5 { mix(low, mid, shade * 2.0) } else { mix(mid, high, shade * 2.0 - 1.0) };

    let from_storm =
        [(x - 0.55) * 1.1, (y + 0.32) * 2.4, (z - 0.78) * 1.1].iter().map(|d| d * d).sum::<f64>().sqrt()
            + warp * 0.12;
    let color = if from_storm < 0.4 {
        let storm = mix(hot, high, unit((from_storm * 26.0).sin().abs() * 0.5));
        mix(base, storm, unit((0.36 - from_storm) * 7.0))
    } else {
        base
    };
    Point { color, height: 0.5, lava: 0.0, wet: 0.0, city: 0.0 }
}

fn rock(p: &Planet, [x, y, z]: [f64; 3]) -> Point {
    let (low, mid, high, hot) = (color(p.low), color(p.mid), color(p.high), color(p.hot));
    let offset = f64::from(p.seed) * 1.37;
    let sea = 0.28 + f64::from(p.water) * 0.0042;
    let deep = mix(low, [4.0, 8.0, 24.0], 0.62);
    let sand = mix(mid, high, 0.55);
    let dark = mix(mid, [20.0, 18.0, 16.0], 0.28);

    let land = layered(x * 1.7 + offset, y * 1.7 + offset, z * 1.7 + 9.0, 8);
    let detail = layered(x * 5.0 + 3.0, y * 5.0 + offset, z * 5.0, 5);

    let mut point = if land < sea && p.water > 0 {
        let water = mix(deep, low, unit((land - sea + 0.2) * 5.0));
        let shore = (land - sea + 0.022) * 30.0;
        let color = if shore > 0.0 { mix(water, mix(low, sand, 0.45), shore) } else { water };
        Point { color, height: 0.3, lava: 0.0, wet: 1.0, city: 0.0 }
    } else {
        let climb = unit((land + (detail - 0.5) * 0.05 - sea.max(0.3)) / 0.34);
        let color = if climb < 0.08 {
            mix(sand, mid, climb / 0.08)
        } else if climb < 0.45 {
            mix(mid, dark, (climb - 0.08) / 0.37)
        } else {
            mix(dark, high, (climb - 0.45) / 0.55)
        };
        let shade = if detail < 0.5 { (0.5 - detail) * 0.55 } else { 0.0 };
        let city = if p.city > 0 && climb < 0.5 {
            let region = noise(x * 11.0 + offset, y * 11.0, z * 11.0);
            let lights = noise(x * 70.0, y * 70.0 + offset, z * 70.0);
            unit((region - 0.86 + f64::from(p.city) * 0.0042) * 3.0)
                * unit((lights - 0.56) * 6.0)
                * (1.0 - climb)
        } else {
            0.0
        };
        Point {
            color: mix(color, [0.0; 3], shade),
            height: 0.33 + (land - sea.min(0.34)) * 2.2 + (detail - 0.5) * 0.28,
            lava: 0.0,
            wet: 0.0,
            city,
        }
    };

    if p.ice > 0 {
        let edge = 1.12 - f64::from(p.ice) * 0.0078;
        let ice = unit((y.abs() + (detail - 0.5) * 0.35 + (land - 0.5) * 0.25 - edge) * 9.0);
        point.color = mix(point.color, [242.0, 247.0, 250.0], ice);
        point.height = lerp(point.height, 0.42 + detail * 0.15, ice);
        point.wet *= 1.0 - ice;
        point.city *= 1.0 - ice;
    }
    if p.glow > 0 {
        let glow = f64::from(p.glow);
        let crack = 1.0 - (layered(x * 2.2 + 4.0 + offset, y * 2.2, z * 2.2, 5) * 2.0 - 1.0).abs();
        let lava = unit((crack - 0.975 + glow * 0.0012) * (15.0 - glow * 0.06));
        point.color = mix(point.color, hot, lava);
        point.height -= lava * 0.25;
        point.lava = lava;
    }
    point
}

fn clouds(p: &Planet, [x, y, z]: [f64; 3]) -> f64 {
    if p.clouds == 0 {
        return 0.0;
    }
    let offset = f64::from(p.seed);
    let clear = 0.72 - f64::from(p.clouds) * 0.0034;
    let warp = layered(x * 2.2 + offset, y * 4.0, z * 2.2, 3);
    unit((layered(x * 3.0 + warp * 2.0 + offset, y * 5.0 + warp, z * 3.0, 5) - clear) * 4.5)
}

fn on_sphere(column: usize, row: usize, width: usize, height: usize) -> [f64; 3] {
    let down = (row as f64 + 0.5) / height as f64 * PI;
    let around = column as f64 / width as f64 * 2.0 * PI;
    [-around.cos() * down.sin(), down.cos(), around.sin() * down.sin()]
}

/// Paints rows on every processor core.
fn paint(width: usize, height: usize, pixel: impl Fn(usize, usize) -> [u8; 4] + Sync) -> Vec<u8> {
    let mut rgba = vec![0; width * height * 4];
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let rows = height.div_ceil(workers);
    std::thread::scope(|scope| {
        for (block, part) in rgba.chunks_mut(rows * width * 4).enumerate() {
            let pixel = &pixel;
            scope.spawn(move || {
                for (i, out) in part.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    *out = pixel(i % width, block * rows + i / width);
                }
            });
        }
    });
    rgba
}

fn byte(v: f64) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn sky(p: &Planet) -> Texture {
    let (width, height) = (256, 160);
    let (air, rings) = (color(p.air), color(p.rings));
    let offset = f64::from(p.seed);
    let rgba = paint(width, height, |i, j| {
        let (x, y) = (i as f64 / 62.0, j as f64 / 62.0);
        let q = layered(x + offset, y, 3.0, 4);
        let a = unit((layered(x + q * 2.0, y + q * 2.0 + offset, 5.0, 5) - 0.5) * 2.6);
        let b = unit((layered(x * 1.3 + q * 2.0, y * 1.3, offset, 5) - 0.54) * 2.6);
        let channel =
            |k: usize| byte(([10.0, 12.0, 18.0][k] + air[k] * a * 0.26 + rings[k] * b * 0.22) / 255.0);
        [channel(0), channel(1), channel(2), 255]
    });
    Texture { width, height, rgba }
}

pub fn maps(p: &Planet, width: usize) -> Maps {
    let height = width / 2;
    let sample = |i, j| match p.kind {
        Kind::Gas => gas(p, on_sphere(i, j, width, height)),
        Kind::Rock => rock(p, on_sphere(i, j, width, height)),
    };
    let ground = paint(width, height, |i, j| {
        let point = sample(i, j);
        let c = point.color.map(|v| byte(v / 255.0));
        [c[0], c[1], c[2], byte(point.height)]
    });
    let extras = paint(width, height, |i, j| {
        let point = sample(i, j);
        let cloud = clouds(p, on_sphere(i, j, width, height));
        [byte(point.lava), byte(point.wet), byte(point.city), byte(cloud)]
    });
    let texture = |rgba| Texture { width, height, rgba };
    Maps { ground: texture(ground), extras: texture(extras), sky: sky(p) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::PRESETS;

    fn average(t: &Texture, channel: usize) -> f64 {
        let values = t.rgba.iter().skip(channel).step_by(4);
        values.map(|v| f64::from(*v)).sum::<f64>() / (t.width * t.height) as f64
    }

    #[test]
    fn the_same_planet_always_paints_the_same() {
        for (_, planet) in &PRESETS {
            assert_eq!(maps(planet, 64), maps(planet, 64));
        }
    }

    #[test]
    fn sliders_do_what_they_say() {
        let base = PRESETS[0].1.clone();
        let extras = |p: Planet| maps(&p, 64).extras;
        let wet = |water| average(&extras(Planet { water, ice: 0, ..base.clone() }), 1);
        assert!(wet(0) == 0.0 && wet(30) < wet(80));
        let lava = |glow| average(&extras(Planet { glow, ..base.clone() }), 0);
        assert!(lava(0) == 0.0 && lava(30) < lava(90));
        let cloud = |clouds| average(&extras(Planet { clouds, ..base.clone() }), 3);
        assert!(cloud(0) == 0.0 && cloud(20) < cloud(90));
    }

    #[test]
    fn noise_matches_version_0_1() {
        assert!((hash(1, 2, 3) - 0.6911013714715609).abs() < 1e-12);
        assert!((layered(1.3, -2.7, 0.4, 5) - 0.44185176884986554).abs() < 1e-12);
    }
}
