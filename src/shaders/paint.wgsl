// Moves the corners of the triangles to their place in the picture.

struct View {
    // The size of the painting in output pixels.
    size: vec2f,
    // How far the picture is shifted in this pass, from -1 to 1 over the whole picture.
    shift: vec2f,
}

struct Corner {
    @builtin(position) place: vec4f,
    // The position in the painting in output pixels, from the bottom left.
    @location(0) v_position: vec2f,
    @location(1) v_color: vec4f,
}

@group(0) @binding(0) var<uniform> view: View;

// The first row of the picture is the one with the largest y, as in files.
@vertex
fn main(@location(0) position: vec2f, @location(1) color: vec4f) -> Corner {
    let place = position / view.size * 2. - 1. + view.shift;
    return Corner(vec4f(place, 0., 1.), position, color);
}

// For the shapes of clips, which have no color.
@fragment
fn nothing() -> @location(0) vec4f {
    return vec4f(0.);
}

@fragment
fn white() -> @location(0) vec4f {
    return vec4f(1.);
}
