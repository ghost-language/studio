// One step of Conway's Game of Life. The image is the world: a white pixel is a cell that is alive.

struct Numbers { seed: f32 }

fn is_alive(at: vec2f) -> i32 {
    // `fract` goes on at the opposite edge.
    return select(0, 1, texel(fract(at)).r > 0.5);
}

fn random(at: vec2f) -> f32 {
    var mixed = fract(at.xyx * 0.1031 + numbers.seed);
    mixed += dot(mixed, mixed.yzx + 33.33);
    return fract((mixed.x + mixed.y) * mixed.z);
}

fn paint(pixel: Pixel) -> vec4f {
    if (numbers.seed > 0.0) {
        return vec4f(vec3f(step(0.7, random(pixel.position.xy))), 1.0);
    }
    let cell = 1.0 / texture_size();
    var neighbors = -is_alive(pixel.uv);
    for (var x = -1; x <= 1; x++) {
        for (var y = -1; y <= 1; y++) {
            neighbors += is_alive(pixel.uv + vec2f(f32(x), f32(y)) * cell);
        }
    }
    let lives = neighbors == 3 || (neighbors == 2 && is_alive(pixel.uv) == 1);
    return vec4f(vec3f(select(0.0, 1.0, lives)), 1.0);
}
