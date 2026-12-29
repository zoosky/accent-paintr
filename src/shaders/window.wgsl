// Shows the picture in the window.

struct Place {
    // Where the picture is in the window, from the top left.
    corner: vec2i,
    size: vec2i,
    // Whether the window expects sRGB instead of linear light.
    encode: u32,
}

@group(0) @binding(0) var<uniform> place: Place;
@group(0) @binding(1) var picture: texture_2d<f32>;

// One triangle that covers the whole window.
@vertex
fn corner(@builtin(vertex_index) index: u32) -> @builtin(position) vec4f {
    return vec4f(f32(index & 1u) * 4. - 1., f32(index >> 1u) * 4. - 1., 0., 1.);
}

fn finish(light: vec3f) -> vec4f {
    if place.encode == 0u {
        return vec4f(light, 1.);
    }
    let color = clamp(light, vec3f(0.), vec3f(1.));
    let bright = 1.055 * pow(color, vec3f(1. / 2.4)) - 0.055;
    return vec4f(select(bright, color * 12.92, color <= vec3f(0.0031308)), 1.);
}

@fragment
fn show(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let pixel = vec2i(position.xy) - place.corner;
    if any(pixel < vec2i(0)) || any(pixel >= place.size) {
        // The space around the picture.
        return finish(vec3f(0.05));
    }
    let size = vec2i(textureDimensions(picture));
    let texels_per_pixel = vec2f(size) / vec2f(place.size);

    // The mean of the texels under this pixel. If there are many, a grid of 8 by 8 is enough.
    let start = vec2i(floor(vec2f(pixel) * texels_per_pixel));
    let count = clamp(vec2i(round(texels_per_pixel)), vec2i(1), vec2i(8));
    let distance = max(texels_per_pixel / vec2f(count), vec2f(1.));
    var sum = vec3f(0.);
    for (var y = 0; y < count.y; y++) {
        for (var x = 0; x < count.x; x++) {
            let texel = start + vec2i(vec2f(vec2i(x, y)) * distance);
            sum += textureLoad(picture, min(texel, size - 1), 0).rgb;
        }
    }
    // The color is already multiplied by its opacity. The window is not transparent.
    return finish(sum / f32(count.x * count.y));
}
