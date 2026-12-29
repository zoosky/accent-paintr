// Paints with an image.

struct View {
    size: vec2f,
    shift: vec2f,
}

// The rectangle of the image in output pixels.
struct Place {
    corner: vec4f,
    size: vec4f,
}

@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var<uniform> place: Place;
@group(2) @binding(0) var image: texture_2d<f32>;
@group(2) @binding(1) var plain_sampler: sampler;
// For images that are painted smaller.
@group(2) @binding(2) var shrinking_sampler: sampler;

// Where the 4 samples of a pixel are, from its center. All graphics cards have the same places. Here,
// y grows upwards.
const SAMPLES = array<vec2f, 4>(
    vec2f(-0.125, 0.375),
    vec2f(0.375, 0.125),
    vec2f(-0.375, -0.125),
    vec2f(0.125, -0.375),
);

struct Paint {
    @location(0) color: vec4f,
    @builtin(sample_mask) samples: u32,
}

@fragment
fn main(@location(0) v_position: vec2f, @location(1) v_color: vec4f) -> Paint {
    let pixel = abs(vec2f(dpdx(v_position.x), dpdy(v_position.y)));
    // The edges of the image are as smooth as those of paths, because each sample is checked.
    var samples = 0u;
    for (var i = 0u; i < 4u; i++) {
        var places = SAMPLES;
        let place_in_image = v_position + places[i] * pixel - place.corner.xy;
        if all(place_in_image >= vec2f(0.)) && all(place_in_image <= place.size.xy) {
            samples |= 1u << i;
        }
    }

    // Each pass shifts the picture to smooth the edges. The image would be blurred by that.
    let position = v_position + view.shift * view.size / 2.;
    let part = (position - place.corner.xy) / place.size.xy;
    let middle = vec2f(part.x, 1. - part.y);
    let step = pixel / place.size.xy;
    var color: vec4f;
    if all(step * vec2f(textureDimensions(image)) < vec2f(1.001)) {
        // Some graphics cards change the colors with the other sampler.
        color = textureSampleLevel(image, plain_sampler, middle, 0.);
    } else {
        color = textureSampleGrad(image, shrinking_sampler, middle, vec2f(step.x, 0.), vec2f(0., step.y));
    }
    if color.a <= 0. {
        return Paint(vec4f(0.), samples);
    }
    return Paint(vec4f(color.rgb / color.a, color.a), samples);
}
