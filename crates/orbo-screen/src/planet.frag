// The whole scene in one pass. Distances are in planet space, where the planet's radius is BALL
// and the rings lie flat at y = 0.
const float PI = 3.14159265;
const float BALL = 1.22;
const float AIR = 1.36;
const float RING = 1.58;

in vec2 at;
out vec4 painted;

uniform sampler2D ground;
uniform sampler2D extras;
uniform sampler2D sky;
uniform mat3 to_planet;
uniform vec3 eye;
uniform vec3 sun;
uniform vec3 sun_color;
uniform float spin;
uniform float bump;
uniform float pixel;
uniform float ring_width;
uniform vec2 ring_lit;
uniform vec3 ring_color;
uniform vec3 air_color;
uniform vec3 lava_color;
uniform vec4 moons[6];
uniform int moon_count;
uniform int moon_selected;

vec3 linear(vec3 c) { return pow(c, vec3(2.2)); }

float hash(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

float grain(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}

vec3 turned(vec3 v, float a) {
    float c = cos(a), s = sin(a);
    return vec3(v.x * c - v.z * s, v.y, v.x * s + v.z * c);
}

vec2 map(vec3 n) { return vec2(atan(n.z, -n.x) / (2.0 * PI), acos(clamp(n.y, -1.0, 1.0)) / PI); }

// Distance along the ray to a ball, how far the ray misses its middle, and where it passes closest.
vec3 meet(vec3 dir, vec3 middle, float radius) {
    vec3 to = middle - eye;
    float along = dot(to, dir);
    float miss = length(to - dir * along);
    return vec3(along - sqrt(max(radius * radius - miss * miss, 0.0)), miss, along);
}

vec3 background() {
    vec3 c = texture(sky, vec2(at.x, -at.y) * 0.5 + 0.5).rgb;
    vec2 cell = (at * vec2(400.0, 240.0)) / 14.0;
    vec2 id = floor(cell);
    float here = step(0.93, hash(id + 7.0));
    vec2 star = vec2(hash(id + 1.0), hash(id + 2.0)) * 0.7 + 0.15;
    float glow = smoothstep(0.1, 0.0, length(fract(cell) - star)) * here * (0.3 + 0.7 * hash(id + 3.0));
    return linear(c) + vec3(0.72, 0.78, 0.86) * glow * 0.6;
}

vec3 planet(vec3 n) {
    vec3 local = turned(n, spin);
    vec2 uv = map(local);
    vec4 land = texture(ground, uv);
    vec4 more = texture(extras, uv);

    vec2 texel = 1.0 / vec2(textureSize(ground, 0));
    float east = texture(ground, uv + vec2(texel.x, 0)).a - texture(ground, uv - vec2(texel.x, 0)).a;
    float south = texture(ground, uv + vec2(0, texel.y)).a - texture(ground, uv - vec2(0, texel.y)).a;
    float round = max(sqrt(1.0 - local.y * local.y), 0.08);
    vec3 e = vec3(local.z, 0.0, -local.x) / round;
    vec3 s = cross(local, e);
    vec3 rough = turned(normalize(local - bump * (e * east / round + s * south)), -spin);

    float day = dot(n, sun);
    float light = max(dot(rough, sun), 0.0) * smoothstep(-0.05, 0.15, day);

    // The rings' shadow.
    float reach = -n.y * BALL / (sun.y + 0.0001);
    float r = (length((n * BALL + sun * reach).xz) - RING) / ring_width;
    float shade = step(0.0, reach) * smoothstep(0.0, 0.05, r) * smoothstep(1.0, 0.93, r) * smoothstep(0.0, 0.2, day);
    light *= 1.0 - shade * 0.5;

    vec3 ambient = vec3(0.030, 0.040, 0.066);
    vec3 c = linear(land.rgb) * (sun_color * light * 1.75 + ambient);

    vec3 half_way = normalize(sun + normalize(eye - n * BALL));
    c += sun_color * more.g * pow(max(dot(n, half_way), 0.0), 60.0) * 0.55 * step(0.0, day);
    c += linear(lava_color) * more.r * 1.15;

    float night = smoothstep(0.12, -0.18, day);
    c += vec3(1.0, 0.62, 0.26) * more.b * night * 1.5;

    float cloud = texture(extras, map(turned(n, spin * 1.1))).a;
    c = mix(c, vec3(1.0) * (sun_color * max(day, 0.0) * 1.5 * (1.0 - shade * 0.5) + ambient), cloud * 0.92);

    float edge = 1.0 - max(dot(n, normalize(eye - n * BALL)), 0.0);
    c += linear(air_color) * pow(edge, 3.0) * clamp(day + 0.35, 0.0, 1.0) * 0.8;
    return c;
}

vec3 moon(int i, vec3 n, vec3 where_) {
    vec2 uv = map(n);
    float dust = 0.55 + 0.6 * grain(uv * vec2(18, 9) + float(i) * 7.0) * grain(uv * vec2(44, 22) + float(i));
    float day = max(dot(n, sun), 0.0);
    float behind = step(dot(where_, sun), 0.0);
    float shadow = behind * smoothstep(BALL * 1.04, BALL * 0.93, length(cross(where_, sun)));
    vec3 c = vec3(0.40, 0.375, 0.335) * dust * (sun_color * day * 1.75 * (1.0 - shadow) + vec3(0.03, 0.04, 0.066));
    return i == moon_selected ? c + linear(ring_color) * 0.35 : c;
}

vec4 ring(vec3 p) {
    float r = length(p.xz);
    float across = (r - RING) / ring_width;
    float soft = 2.5 * pixel / ring_width;
    float inside = smoothstep(0.0, soft, across) * smoothstep(1.0, 1.0 - soft, across);
    if (inside <= 0.0) return vec4(0);

    float turn = fract((atan(-p.z, p.x) + 2.6) / (2.0 * PI));
    float lit = step(ring_lit.x, turn) * step(turn, ring_lit.y);
    float gap = smoothstep(0.0, 0.02, abs(across - 0.57) - 0.025);
    float bands = 0.55 + 0.45 * sin(r * 36.0);
    float dust = 0.5 * (grain(vec2(turn * 1100.0, r * 70.0)) + grain(vec2(turn * 420.0 + 9.0, r * 150.0)));
    float bright = 0.4 + 0.75 * dust * bands;

    float behind = step(dot(p, sun), 0.0);
    bright *= 1.0 - 0.82 * behind * smoothstep(BALL * 1.04, BALL * 0.93, length(cross(p, sun)));

    vec3 c = mix(vec3(0.2, 0.2, 0.22), ring_color * 1.25, lit) * bright;
    return vec4(linear(min(c, 1.0)), inside * gap * (0.72 + 0.28 * dust));
}

void main() {
    vec3 dir = to_planet * normalize(vec3(at * vec2(0.60661706, 0.36397023), -1.0));
    vec3 c = background();

    float ring_at = -eye.y / dir.y;
    vec4 rings = ring_at > 0.0 ? ring(eye + dir * ring_at) : vec4(0);

    vec3 ball = meet(dir, vec3(0), BALL);
    float cover = smoothstep(BALL + pixel, BALL - pixel, ball.y) * step(0.0, ball.z);
    float solid_at = cover > 0.0 ? ball.x : 1e6;
    vec3 solid = cover > 0.0 ? planet(normalize(eye + dir * ball.x)) : vec3(0);

    vec3 near = eye + dir * ball.z;
    float haze = clamp((AIR - ball.y) / (AIR - BALL), 0.0, 1.0);
    float sunny = clamp(dot(normalize(near), sun) * 0.7 + 0.5, 0.05, 1.0);
    vec3 air = linear(air_color) * pow(haze, 3.0) * sunny * 0.75 * step(BALL, ball.y);

    for (int i = 0; i < moon_count; i++) {
        vec3 hit = meet(dir, moons[i].xyz, moons[i].w);
        float seen = smoothstep(moons[i].w + pixel, moons[i].w - pixel, hit.y);
        if (seen <= 0.0 || (cover > 0.5 && hit.x > solid_at)) continue;
        vec3 p = eye + dir * hit.x;
        vec3 surface = moon(i, normalize(p - moons[i].xyz), moons[i].xyz);
        solid = mix(cover > 0.0 ? solid : c, surface, seen);
        cover = max(cover, seen);
        solid_at = hit.x;
        air *= 1.0 - seen;
    }

    if (ring_at >= solid_at) c = mix(c, rings.rgb, rings.a);
    c = mix(c, solid, cover) + air;
    if (ring_at < solid_at) c = mix(c, rings.rgb, rings.a);

    painted = vec4(pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2)), 1.0);
}
