// Calculates the mean of the samples of each pixel.

const SAMPLES = 4;

@group(0) @binding(0) var samples: texture_multisampled_2d<f32>;

// One triangle that covers the whole picture.
@vertex
fn corner(@builtin(vertex_index) index: u32) -> @builtin(position) vec4f {
    return vec4f(f32(index & 1u) * 4. - 1., f32(index >> 1u) * 4. - 1., 0., 1.);
}

@fragment
fn mean(@builtin(position) place: vec4f) -> @location(0) vec4f {
    var sum = vec4f(0.);
    for (var i = 0; i < SAMPLES; i++) {
        sum += textureLoad(samples, vec2i(place.xy), i);
    }
    return sum / f32(SAMPLES);
}
