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
@group(2) @binding(1) var image_sampler: sampler;

@fragment
fn main(@location(0) v_position: vec2f, @location(1) v_color: vec4f) -> @location(0) vec4f {
    // Each pass shifts the picture to smooth the edges. The image would be blurred by that.
    let position = v_position + view.shift * view.size / 2.;
    let part = (position - place.corner.xy) / place.size.xy;
    let color = textureSample(image, image_sampler, vec2f(part.x, 1. - part.y));
    if any(part < vec2f(0.)) || any(part > vec2f(1.)) || color.a <= 0. {
        return vec4f(0.);
    }
    return vec4f(color.rgb / color.a, color.a);
}
