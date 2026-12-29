// Shows the panel with the sliders in the window.

struct View {
    // The size of the window in the units of the panel.
    size: vec2f,
    // Whether the window expects sRGB instead of linear light.
    encode: u32,
}

struct Corner {
    @builtin(position) place: vec4f,
    @location(0) part: vec2f,
    @location(1) color: vec4f,
}

@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var picture: texture_2d<f32>;
@group(1) @binding(1) var picture_sampler: sampler;

@vertex
fn corner(
    @location(0) position: vec2f,
    @location(1) part: vec2f,
    @location(2) color: vec4f,
) -> Corner {
    let place = position / view.size * vec2f(2., -2.) + vec2f(-1., 1.);
    return Corner(vec4f(place, 0., 1.), part, color);
}

@fragment
fn paint(corner: Corner) -> @location(0) vec4f {
    // Both are in sRGB, and multiplied with their opacity.
    let color = corner.color * textureSample(picture, picture_sampler, corner.part);
    if view.encode == 1u {
        return color;
    }
    let bright = pow((color.rgb + 0.055) / 1.055, vec3f(2.4));
    return vec4f(select(bright, color.rgb / 12.92, color.rgb <= vec3f(0.04045)), color.a);
}
