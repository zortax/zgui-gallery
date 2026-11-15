// A small scene, raymarched: a ground plane with a grid, up to four primitives with materials,
// one sun with soft shadows, ambient occlusion and a sky gradient.
//
// A paint effect's parameters are one 64-byte block, so the scene arrives packed into sixteen
// words. `shader.rs` writes them; the decoders below read them back. Every quantity has a range
// and a bit count, and the editor rounds what it stores to the same steps, so what the panel
// says is what the shader draws.

struct Params {
    // x: the orbit's yaw and pitch; y: the point it turns about, on the floor plan; z: the
    // flags, that point's height and the orbit's distance; w: the world.
    view: vec4<u32>,
    // One word per object in each of these, indexed by the object's slot.
    // Where it stands on the floor plan: X and Z.
    place: vec4<u32>,
    // Its height, scale, roughness and metallic.
    form: vec4<u32>,
    // Its rotation, colour, kind and whether it shows.
    look: vec4<u32>,
}

const PI: f32 = 3.14159265;
const TAU: f32 = 6.28318531;
// The vertical field of view, and half its tangent.
const HALF_FOV_TAN: f32 = 0.36397;
const FAR: f32 = 80.0;
// An orthographic view casts parallel rays from a plane this far behind the point it orbits,
// so the scene is in front of them however far the view is zoomed out.
const ORTHO_BACK: f32 = 40.0;
const GROUND: i32 = 4;
const NOTHING: i32 = -1;

// Material colours and sky colours, in sRGB. The swatches in `data.rs` are the same sixteen.
const PALETTE = array<vec3<f32>, 16>(
    vec3<f32>(0.910, 0.894, 0.863), vec3<f32>(0.604, 0.604, 0.588),
    vec3<f32>(0.227, 0.231, 0.247), vec3<f32>(0.710, 0.322, 0.231),
    vec3<f32>(0.851, 0.467, 0.290), vec3<f32>(0.949, 0.663, 0.231),
    vec3<f32>(0.910, 0.831, 0.302), vec3<f32>(0.478, 0.604, 0.290),
    vec3<f32>(0.247, 0.620, 0.498), vec3<f32>(0.184, 0.561, 0.616),
    vec3<f32>(0.184, 0.373, 0.816), vec3<f32>(0.294, 0.310, 0.722),
    vec3<f32>(0.541, 0.361, 0.780), vec3<f32>(0.839, 0.353, 0.541),
    vec3<f32>(0.831, 0.635, 0.290), vec3<f32>(0.769, 0.431, 0.243),
);
const SKY = array<vec3<f32>, 16>(
    vec3<f32>(0.353, 0.561, 0.847), vec3<f32>(0.498, 0.698, 0.925),
    vec3<f32>(0.725, 0.827, 0.933), vec3<f32>(0.875, 0.910, 0.949),
    vec3<f32>(0.663, 0.690, 0.722), vec3<f32>(0.365, 0.400, 0.439),
    vec3<f32>(0.341, 0.290, 0.561), vec3<f32>(0.878, 0.604, 0.541),
    vec3<f32>(0.953, 0.698, 0.420), vec3<f32>(0.851, 0.376, 0.231),
    vec3<f32>(0.078, 0.102, 0.180), vec3<f32>(0.169, 0.208, 0.345),
    vec3<f32>(0.749, 0.890, 0.839), vec3<f32>(0.914, 0.863, 0.753),
    vec3<f32>(0.290, 0.302, 0.322), vec3<f32>(0.788, 0.800, 0.820),
);

// ---- Unpacking ------------------------------------------------------------------------------

fn bits(word: u32, offset: u32, count: u32) -> u32 {
    return (word >> offset) & ((1u << count) - 1u);
}

// A field stored as a fraction of its range, from zero to one.
fn fraction(word: u32, offset: u32, count: u32) -> f32 {
    return f32(bits(word, offset, count)) / f32((1u << count) - 1u);
}

fn ranged(word: u32, offset: u32, count: u32, low: f32, high: f32) -> f32 {
    return mix(low, high, fraction(word, offset, count));
}

// An angle stored as a count of `1 / 2^count` turns.
fn turn(word: u32, offset: u32, count: u32) -> f32 {
    return f32(bits(word, offset, count)) / f32(1u << count) * TAU;
}

// X and Z on the floor plan, 16 bits each.
fn floor_plan(word: u32) -> vec2<f32> {
    return vec2<f32>(ranged(word, 0u, 16u, -16.0, 16.0), ranged(word, 16u, 16u, -16.0, 16.0));
}

fn linear(srgb: vec3<f32>) -> vec3<f32> {
    return pow(srgb, vec3<f32>(2.2));
}

struct Object {
    position: vec3<f32>,
    // World to object, for the rotation alone.
    inverse: mat3x3<f32>,
    scale: f32,
    albedo: vec3<f32>,
    roughness: f32,
    metallic: f32,
    kind: u32,
    shown: bool,
}

struct Camera {
    // The point it orbits.
    pivot: vec3<f32>,
    eye: vec3<f32>,
    forward: vec3<f32>,
    right: vec3<f32>,
    up: vec3<f32>,
    distance: f32,
    ortho: bool,
}

struct World {
    zenith: vec3<f32>,
    horizon: vec3<f32>,
    sun: vec3<f32>,
    ambient: f32,
}

var<private> objects: array<Object, 4>;
var<private> mode: u32;
var<private> selected: i32;
var<private> overlays: bool;
var<private> world: World;
// The floor is solid seen from above. From below it is only its grid, as in an editor.
var<private> above: bool;

fn rotation(x: f32, y: f32, z: f32) -> mat3x3<f32> {
    let cx = cos(x);
    let sx = sin(x);
    let cy = cos(y);
    let sy = sin(y);
    let cz = cos(z);
    let sz = sin(z);
    let rx = mat3x3<f32>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, cx, sx), vec3<f32>(0.0, -sx, cx));
    let ry = mat3x3<f32>(vec3<f32>(cy, 0.0, -sy), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(sy, 0.0, cy));
    let rz = mat3x3<f32>(vec3<f32>(cz, sz, 0.0), vec3<f32>(-sz, cz, 0.0), vec3<f32>(0.0, 0.0, 1.0));
    // X, then Y, then Z, as the properties panel lists them.
    return rz * ry * rx;
}

fn decode_object(a: u32, b: u32, c: u32) -> Object {
    var o: Object;
    let plan = floor_plan(a);
    o.position = vec3<f32>(plan.x, ranged(b, 0u, 12u, -4.0, 12.0), plan.y);
    o.scale = max(f32(bits(b, 12u, 8u)) * 0.05, 0.05);
    o.roughness = f32(bits(b, 20u, 5u)) / 20.0;
    o.metallic = f32(bits(b, 25u, 5u)) / 20.0;
    o.inverse = transpose(rotation(turn(c, 0u, 8u), turn(c, 8u, 8u), turn(c, 16u, 8u)));
    o.albedo = linear(PALETTE[bits(c, 24u, 4u)]);
    o.kind = bits(c, 28u, 2u);
    o.shown = bits(c, 30u, 1u) == 1u;
    return o;
}

fn decode(params: Params) -> Camera {
    for (var i = 0u; i < 4u; i++) {
        objects[i] = decode_object(params.place[i], params.form[i], params.look[i]);
    }

    let flags = params.view.z;
    mode = bits(flags, 0u, 2u);
    selected = i32(bits(flags, 2u, 3u)) - 1;
    overlays = bits(flags, 5u, 1u) == 1u;

    let w = params.view.w;
    world.zenith = linear(SKY[bits(w, 0u, 4u)]);
    world.horizon = linear(SKY[bits(w, 4u, 4u)]);
    let azimuth = turn(w, 8u, 8u);
    let elevation = fraction(w, 16u, 7u) * 0.5 * PI;
    world.sun = vec3<f32>(cos(elevation) * sin(azimuth), sin(elevation), cos(elevation) * cos(azimuth));
    world.ambient = f32(bits(w, 23u, 5u)) / 20.0;

    let yaw = turn(params.view.x, 0u, 16u);
    let pitch = ranged(params.view.x, 16u, 16u, -0.5 * PI, 0.5 * PI);
    let plan = floor_plan(params.view.y);
    // The distance is stored on a log scale, from half a metre to 64 m.
    let distance = 0.5 * exp2(fraction(flags, 19u, 13u) * 7.0);

    var camera: Camera;
    camera.pivot = vec3<f32>(plan.x, ranged(flags, 7u, 12u, -4.0, 12.0), plan.y);
    let back = vec3<f32>(cos(pitch) * sin(yaw), sin(pitch), cos(pitch) * cos(yaw));
    camera.forward = -back;
    // Written from the yaw rather than crossed with the world's up, so looking straight down
    // still has a right.
    camera.right = vec3<f32>(cos(yaw), 0.0, -sin(yaw));
    camera.up = cross(camera.right, camera.forward);
    camera.eye = camera.pivot + back * distance;
    camera.distance = distance;
    camera.ortho = bits(flags, 6u, 1u) == 1u;
    return camera;
}

// ---- Distances ------------------------------------------------------------------------------

// Each primitive is about a unit across at scale one, resting on its own origin's plane.
fn primitive(kind: u32, p: vec3<f32>) -> f32 {
    switch kind {
        case 0u: {
            return length(p) - 0.5;
        }
        case 1u: {
            let q = abs(p) - vec3<f32>(0.46);
            return length(max(q, vec3<f32>(0.0))) + min(max(q.x, max(q.y, q.z)), 0.0) - 0.04;
        }
        case 2u: {
            let q = vec2<f32>(length(p.xz) - 0.38, p.y);
            return length(q) - 0.14;
        }
        default: {
            let d = abs(vec2<f32>(length(p.xz), p.y)) - vec2<f32>(0.36, 0.46);
            return min(max(d.x, d.y), 0.0) + length(max(d, vec2<f32>(0.0))) - 0.04;
        }
    }
}

fn object_distance(i: u32, p: vec3<f32>) -> f32 {
    let o = objects[i];
    if !o.shown {
        return FAR;
    }
    let local = o.inverse * (p - o.position) / o.scale;
    return primitive(o.kind, local) * o.scale;
}

struct Hit {
    distance: f32,
    id: i32,
}

fn things(p: vec3<f32>) -> Hit {
    var best = Hit(FAR, NOTHING);
    for (var i = 0u; i < 4u; i++) {
        let d = object_distance(i, p);
        if d < best.distance {
            best = Hit(d, i32(i));
        }
    }
    return best;
}

// The objects and, seen from above, the floor: what occludes the light that reaches `p`.
fn scene(p: vec3<f32>) -> Hit {
    var best = things(p);
    if above && p.y < best.distance {
        best = Hit(p.y, GROUND);
    }
    return best;
}

// An object's normal, from the slope of the distance around `p`.
fn normal_at(p: vec3<f32>) -> vec3<f32> {
    let e = vec2<f32>(0.0008, -0.0008);
    return normalize(
        e.xyy * things(p + e.xyy).distance + e.yyx * things(p + e.yyx).distance
            + e.yxy * things(p + e.yxy).distance + e.xxx * things(p + e.xxx).distance,
    );
}

// How much of the sun reaches `p`, with a penumbra that widens with distance from the caster.
fn soft_shadow(p: vec3<f32>, to_sun: vec3<f32>) -> f32 {
    var light = 1.0;
    var t = 0.03;
    for (var i = 0; i < 40; i++) {
        let h = things(p + to_sun * t).distance;
        light = min(light, 9.0 * h / t);
        t += clamp(h, 0.03, 0.4);
        if light < 0.002 || t > 14.0 {
            break;
        }
    }
    return smoothstep(0.0, 1.0, saturate(light));
}

fn occlusion(p: vec3<f32>, n: vec3<f32>) -> f32 {
    var hidden = 0.0;
    var weight = 1.0;
    for (var i = 1; i <= 5; i++) {
        let step = 0.06 * f32(i);
        hidden += (step - scene(p + n * step).distance) * weight;
        weight *= 0.7;
    }
    return saturate(1.0 - 2.2 * hidden);
}

// ---- Shading --------------------------------------------------------------------------------

const SUN_COLOR: vec3<f32> = vec3<f32>(1.0, 0.95, 0.86);
const SUN_POWER: f32 = 2.6;
// The floor's albedo, in sRGB.
const FLOOR: vec3<f32> = vec3<f32>(0.36, 0.355, 0.345);

fn sky(direction: vec3<f32>) -> vec3<f32> {
    let up = saturate(direction.y);
    let color = mix(world.horizon, world.zenith, pow(up, 0.55));
    let sun = max(dot(direction, world.sun), 0.0);
    return color + SUN_COLOR * (pow(sun, 900.0) * 6.0 + pow(sun, 12.0) * 0.18);
}

// The light the sky gives a surface facing `n`: its colour, half greyed, so shadows are cool
// without turning blue.
fn fill(n: vec3<f32>) -> vec3<f32> {
    let tint = mix(world.horizon, world.zenith, n.y * 0.5 + 0.5);
    let grey = vec3<f32>(dot(tint, vec3<f32>(0.2126, 0.7152, 0.0722)));
    return mix(grey, tint, 0.55) * world.ambient * 1.9;
}

// What a reflection sees: the sky above the horizon and the sunlit floor below it.
fn environment(direction: vec3<f32>) -> vec3<f32> {
    if direction.y >= 0.0 {
        return sky(direction);
    }
    let floor = linear(FLOOR) * (SUN_COLOR * SUN_POWER * max(world.sun.y, 0.0) + fill(vec3<f32>(0.0, 1.0, 0.0)));
    return mix(floor, world.horizon, pow(1.0 + direction.y, 12.0));
}

// The studio backdrop that the solid, normals and wire modes are drawn against.
fn backdrop(uv: vec2<f32>) -> vec3<f32> {
    let dark = mode == 2u || mode == 3u;
    let top = select(vec3<f32>(0.29, 0.30, 0.315), vec3<f32>(0.18, 0.19, 0.205), dark);
    let bottom = select(vec3<f32>(0.20, 0.205, 0.22), vec3<f32>(0.11, 0.115, 0.125), dark);
    return linear(mix(top, bottom, uv.y));
}

fn sun_light(p: vec3<f32>, n: vec3<f32>, view: vec3<f32>, o_albedo: vec3<f32>, roughness: f32, metallic: f32) -> vec3<f32> {
    let l = world.sun;
    let diffuse = max(dot(n, l), 0.0);
    let shadow = select(0.0, soft_shadow(p + n * 0.002, l), diffuse > 0.0);
    // Halfway between the light and the eye, kept finite where the two point opposite ways.
    let h = (l + view) * inverseSqrt(max(dot(l + view, l + view), 1.0e-8));
    let shine = mix(8.0, 380.0, pow(1.0 - roughness, 2.0));
    let fresnel = mix(vec3<f32>(0.04), o_albedo, metallic);
    let specular = fresnel * pow(max(dot(n, h), 0.0), shine) * (shine + 8.0) / 25.0;
    let base = o_albedo * (1.0 - metallic);
    return (base * diffuse + specular * diffuse) * SUN_COLOR * SUN_POWER * shadow;
}

fn ambient_light(p: vec3<f32>, n: vec3<f32>, view: vec3<f32>, o_albedo: vec3<f32>, roughness: f32, metallic: f32) -> vec3<f32> {
    let ao = occlusion(p, n);
    let base = o_albedo * (1.0 - metallic);
    let r = reflect(-view, n);
    let schlick = pow(1.0 - max(dot(n, view), 0.0), 5.0);
    let f0 = mix(vec3<f32>(0.04), o_albedo, metallic);
    let fresnel = f0 + (vec3<f32>(1.0) - f0) * schlick * (1.0 - roughness);
    // A rough surface reflects a blurrier sky: the reflection leans toward the normal.
    // Half greyed, as a studio light would be, so a metal keeps its own colour.
    let seen = environment(normalize(mix(r, n, roughness * roughness)));
    let reflected = mix(vec3<f32>(dot(seen, vec3<f32>(0.2126, 0.7152, 0.0722))), seen, 0.5);
    let mirror = reflected * fresnel * mix(1.0, 0.35, roughness);
    return (base * fill(n) + mirror * (0.45 + 0.55 * world.ambient)) * ao;
}

// Lines every metre and every ten metres, and the X and Z axes in red and blue. `pixel` is how
// much floor one pixel covers across the ray; along it, toward the horizon, it covers that much
// more again over the sine of the ray's slope, `slope` being the ray's y. Lines stay a pixel
// wide, and a set of lines fades out once its cells would be only a few pixels deep, before it
// shimmers.
fn grid(p: vec3<f32>, pixel: f32, slope: f32) -> vec4<f32> {
    let width = max(pixel, 0.002);
    let deep = pixel / max(abs(slope), 0.02);
    let metre = abs(fract(p.xz + 0.5) - 0.5);
    let minor = (1.0 - smoothstep(width * 0.5, width * 1.5, min(metre.x, metre.y)))
        * (1.0 - smoothstep(0.06, 0.2, deep));
    let ten = abs(fract(p.xz * 0.1 + 0.5) - 0.5) * 10.0;
    let major = (1.0 - smoothstep(width * 0.6, width * 1.8, min(ten.x, ten.y)))
        * (1.0 - smoothstep(0.6, 2.0, deep));
    var color = vec3<f32>(0.5);
    var alpha = max(minor * 0.3, major * 0.5);
    let x_axis = 1.0 - smoothstep(width * 0.8, width * 2.0, abs(p.z));
    let z_axis = 1.0 - smoothstep(width * 0.8, width * 2.0, abs(p.x));
    if x_axis > 0.0 {
        color = mix(color, vec3<f32>(0.85, 0.22, 0.25), x_axis);
        alpha = max(alpha, x_axis * 0.85);
    }
    if z_axis > 0.0 {
        color = mix(color, vec3<f32>(0.25, 0.45, 0.9), z_axis);
        alpha = max(alpha, z_axis * 0.85);
    }
    return vec4<f32>(color, alpha);
}

// Wire-ish lines on a primitive: edges of a box, rings of a torus and a cylinder, and latitude and
// longitude on a sphere, all in the object's own space.
fn wire(i: i32, p: vec3<f32>, pixel: f32) -> f32 {
    let o = objects[i];
    let q = o.inverse * (p - o.position) / o.scale;
    let w = pixel / o.scale * 1.2;
    var d = 1.0;
    switch o.kind {
        case 0u: {
            let lat = asin(clamp(q.y / 0.5, -1.0, 1.0));
            let lon = atan2(q.z, q.x);
            let ring = length(q.xz);
            d = min(abs(fract(lat / (PI / 8.0) + 0.5) - 0.5) * (PI / 8.0) * 0.5,
                    abs(fract(lon / (PI / 8.0) + 0.5) - 0.5) * (PI / 8.0) * ring);
        }
        case 1u: {
            let near = vec3<f32>(0.5) - abs(q);
            // An edge is where two faces meet: the second-nearest face is near too. The edges
            // are rounded, so "near" starts a little inside.
            d = max(max(min(near.x, near.y), min(max(near.x, near.y), near.z)) - 0.02, 0.0);
        }
        case 2u: {
            let lon = atan2(q.z, q.x);
            let around = atan2(q.y, length(q.xz) - 0.38);
            d = min(abs(fract(lon / (PI / 12.0) + 0.5) - 0.5) * (PI / 12.0) * 0.4,
                    abs(fract(around / (PI / 4.0) + 0.5) - 0.5) * (PI / 4.0) * 0.14);
        }
        default: {
            let lon = atan2(q.z, q.x);
            let side = abs(fract(lon / (PI / 8.0) + 0.5) - 0.5) * (PI / 8.0) * 0.36;
            let rim = abs(abs(q.y) - 0.46);
            d = min(side, rim);
        }
    }
    return 1.0 - smoothstep(w * 0.6, w * 1.6, d);
}

fn shade(in: ShaderInput, params: Params) -> vec4<f32> {
    let camera = decode(params);
    let ndc = vec2<f32>(2.0 * in.local.x - in.size.x, in.size.y - 2.0 * in.local.y) / in.size.y;
    let half_height = camera.distance * HALF_FOV_TAN;
    var origin = camera.eye;
    var direction = normalize(camera.forward + (camera.right * ndc.x + camera.up * ndc.y) * HALF_FOV_TAN);
    // How wide one pixel is at one unit along the ray (perspective), or everywhere (ortho).
    var spread = 2.0 * HALF_FOV_TAN / in.size.y;
    var flat_spread = 0.0;
    if camera.ortho {
        origin = camera.pivot - camera.forward * ORTHO_BACK + (camera.right * ndc.x + camera.up * ndc.y) * half_height;
        direction = camera.forward;
        flat_spread = 2.0 * half_height / in.size.y;
        spread = 0.0;
    }

    above = origin.y > 0.0;
    // The floor is a plane, so where the ray meets it is worked out rather than marched to: a ray
    // that skims the floor would spend every step of the march creeping along it.
    var floor_t = FAR;
    if above && direction.y < 0.0 {
        floor_t = min(-origin.y / direction.y, FAR);
    }

    // March to the objects in front of the floor. Along the way, note how close the ray passed to
    // the selected object, for its outline.
    var t = 0.0;
    var hit = Hit(FAR, NOTHING);
    var closest = FAR;
    var closest_t = 0.0;
    for (var i = 0; i < 120; i++) {
        let p = origin + direction * t;
        let h = things(p);
        let width = t * spread + flat_spread;
        if selected >= 0 {
            let near = object_distance(u32(selected), p) / max(width, 1.0e-5);
            if near < closest {
                closest = near;
                closest_t = t;
            }
        }
        // Close enough when the surface is a third of a pixel away.
        if h.distance < 0.0004 + width * 0.35 {
            hit = h;
            break;
        }
        t += h.distance;
        if t > floor_t {
            break;
        }
    }
    if hit.id == NOTHING && floor_t < FAR {
        hit = Hit(0.0, GROUND);
        t = floor_t;
    }

    let p = origin + direction * t;
    let pixel = t * spread + flat_spread;
    let view = -direction;
    var color: vec3<f32>;
    var alpha = 1.0;

    if hit.id == NOTHING {
        color = select(backdrop(in.uv), sky(direction), mode == 1u);
        // Seen from below, the floor's grid is drawn where the ray crosses it.
        let crossing = -origin.y / direction.y;
        if overlays && !above && crossing > 0.0 && crossing < FAR {
            let lines = grid(origin + direction * crossing, crossing * spread + flat_spread, direction.y);
            color = mix(color, lines.rgb, lines.a * 0.6 * (1.0 - smoothstep(18.0, 70.0, crossing)));
        }
    } else if hit.id == GROUND {
        let horizon_fade = smoothstep(18.0, 70.0, t);
        if mode == 1u {
            let ground = linear(FLOOR);
            let n = vec3<f32>(0.0, 1.0, 0.0);
            color = sun_light(p, n, view, ground, 0.9, 0.0) + ambient_light(p, n, view, ground, 0.9, 0.0);
            color = mix(color, sky(direction), horizon_fade);
        } else {
            let floor = linear(select(vec3<f32>(0.26, 0.265, 0.28), vec3<f32>(0.15, 0.155, 0.165), mode >= 2u));
            // Contact shadows under the objects, even in the flat modes, so they sit on the floor.
            color = floor * mix(0.55, 1.0, occlusion(p, vec3<f32>(0.0, 1.0, 0.0)));
            color = mix(color, backdrop(in.uv), horizon_fade);
        }
        if overlays {
            let lines = grid(p, pixel, direction.y);
            color = mix(color, lines.rgb, lines.a * (1.0 - horizon_fade));
        }
    } else {
        let o = objects[hit.id];
        let n = normal_at(p);
        switch mode {
            case 0u: {
                // Solid: studio light from over the viewer's shoulder, on a neutral clay.
                let key = normalize(camera.up * 0.6 - camera.right * 0.4 + view);
                let clay = mix(vec3<f32>(0.62), o.albedo * 0.9 + 0.08, 0.35);
                let lambert = max(dot(n, key), 0.0) * 0.8 + 0.25 * (n.y * 0.5 + 0.5);
                color = clay * lambert * occlusion(p, n);
                color += vec3<f32>(0.08) * pow(max(dot(reflect(-view, n), key), 0.0), 24.0);
            }
            case 1u: {
                color = sun_light(p, n, view, o.albedo, o.roughness, o.metallic)
                    + ambient_light(p, n, view, o.albedo, o.roughness, o.metallic);
            }
            case 2u: {
                color = linear(n * 0.5 + 0.5);
            }
            default: {
                let facing = abs(dot(n, view));
                color = linear(mix(vec3<f32>(0.17, 0.18, 0.2), vec3<f32>(0.25, 0.26, 0.29), facing));
                let lines = wire(hit.id, p, pixel);
                let ink = select(vec3<f32>(0.78, 0.8, 0.84), vec3<f32>(1.0, 0.62, 0.22), hit.id == selected);
                color = mix(color, linear(ink), lines);
            }
        }
        if hit.id == selected && overlays && mode != 3u {
            // A rim of the selection colour where the surface turns away.
            let rim = pow(1.0 - saturate(dot(n, view)), 3.0);
            color = mix(color, vec3<f32>(1.0, 0.55, 0.12), rim * 0.55);
        }
    }

    // The outline: pixels whose ray passed within two pixels of the selected object without
    // hitting it, and not behind something nearer.
    if overlays && selected >= 0 && hit.id != selected && closest < 2.0 && (hit.id == NOTHING || closest_t <= t + 0.05) {
        let edge = 1.0 - smoothstep(1.0, 2.0, closest);
        color = mix(color, vec3<f32>(1.0, 0.55, 0.12), edge);
    }

    // The lit preview goes through a gentle filmic curve; the flat modes are shown as they are.
    if mode == 1u {
        color = color / (color + vec3<f32>(0.85)) * 1.85;
    }
    color = pow(saturate(color), vec3<f32>(1.0 / 2.2));
    return premultiplied(color, alpha);
}
