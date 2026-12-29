#version 400

uniform uint seed;
uniform vec2 size;
uniform vec3 ground;
uniform vec3 upper;
uniform vec3 middle;
uniform vec3 lower;
uniform vec2 gaps;

in vec2 v_position;

out vec4 frag;

// An integer hash gives the same noise on every GPU.
float hash(ivec2 p, uint layer) {
  uint h = uint(p.x) * 374761393u + uint(p.y) * 668265263u + (seed * 31u + layer) * 2246822519u;
  h = (h ^ (h >> 13)) * 1274126177u;
  h = (h ^ (h >> 16)) * 2654435761u;
  return float((h ^ (h >> 15)) & 0xffffffu) / 16777215.;
}

float noise(vec2 p, uint layer) {
  ivec2 i = ivec2(floor(p));
  vec2 f = fract(p);
  f = f * f * f * (f * (f * 6. - 15.) + 10.);
  return mix(
    mix(hash(i, layer), hash(i + ivec2(1, 0), layer), f.x),
    mix(hash(i + ivec2(0, 1), layer), hash(i + ivec2(1, 1), layer), f.x),
    f.y);
}

float fbm(vec2 p, uint layer) {
  float sum = 0.;
  float strength = 0.5;
  for (int i = 0; i < 5; i++) {
    sum += strength * noise(p, layer + uint(i));
    p = mat2(1.6, 1.2, -1.2, 1.6) * p;
    strength *= 0.5;
  }
  return sum;
}

float luminance(vec3 color) {
  return dot(color, vec3(0.2126, 0.7152, 0.0722));
}

// Moves a color away from gray.
vec3 rich(vec3 color, float amount) {
  return max(mix(vec3(luminance(color)), color, amount), 0.);
}

// How light the ground is, from 0 for the dark ones to 1 for sand.
float lightness() {
  return smoothstep(0.25, 0.5, luminance(ground));
}

// A pencil stroke from `a` to `b` by hand: it wavers, and the grain of the canvas breaks it up.
float stroke(vec2 p, vec2 a, vec2 b, uint layer) {
  float span = length(b - a);
  vec2 along = (b - a) / span;
  float t = dot(p - a, along);
  float waver = 0.007 * (noise(vec2(t * 5., 0.5), layer) - 0.5)
    + 0.0016 * (noise(vec2(t * 40., 0.5), layer + 1u) - 0.5);
  float away = abs(dot(p - a, vec2(-along.y, along.x)) + waver);
  float width = max(0.0021, 1.5 / min(size.x, size.y));
  float ends = smoothstep(0., 0.05, t) * smoothstep(0., 0.05, span - t);
  float pressure = 0.15 + 0.85 * noise(vec2(t * 6., 0.5), layer + 2u);
  float grain = smoothstep(0.2, 0.65, noise(p * 330., layer + 3u));
  return (1. - smoothstep(0.3 * width, width, away)) * ends * pressure * (0.35 + 0.65 * grain);
}

// The guide lines of a field, which cross at the corners, and a few loose strokes inside.
float pencil(vec2 p, vec2 low, vec2 high, uint layer) {
  vec2 a = low + 0.02;
  vec2 b = high - 0.02;
  float over = 0.035;
  float marks = stroke(p, vec2(a.x - over, a.y), vec2(b.x + over, a.y), layer);
  marks = max(marks, stroke(p, vec2(a.x - over, b.y), vec2(b.x + over, b.y), layer + 4u));
  marks = max(marks, stroke(p, vec2(a.x, a.y - over), vec2(a.x, b.y + over), layer + 8u));
  marks = max(marks, stroke(p, vec2(b.x, a.y - over), vec2(b.x, b.y + over), layer + 12u));
  for (int i = 0; i < 5; i++) {
    uint l = layer + 16u + uint(i) * 4u;
    float x = mix(a.x, b.x, 0.7 * hash(ivec2(i, 1), l));
    float y = mix(a.y, b.y, (float(i) + hash(ivec2(i, 2), l)) / 5.);
    float reach = (b.x - x) * (0.3 + 0.65 * hash(ivec2(i, 3), l));
    float slant = 0.22 * (b.y - a.y) * (hash(ivec2(i, 4), l) - 0.5);
    marks = max(marks, 0.8 * stroke(p, vec2(x, y), vec2(x + reach, y + slant), l));
  }
  return marks;
}

// Brushes a field over `below`, in thin coats that each end at a slightly different edge.
vec3 field(vec3 below, vec3 color, vec2 p, vec2 low, vec2 high, uint layer) {
  vec2 center = (low + high) / 2.;
  vec2 d = abs(p - center) - (high - low) / 2.;
  // The distance to the edge, negative inside, with rounded corners.
  float edge = length(max(d + 0.03, 0.)) + min(max(d.x, d.y) + 0.03, 0.) - 0.03;

  // A light ground would make thin paint look chalky, so the field gets an underpainting first,
  // in a deeper color with some wine red.
  float base = 0.055 * (fbm(p * 4., layer) - 0.5) + 0.022 * (fbm(p * 30., layer + 5u) - 0.5);
  vec3 under = pow(rich(color, 1.08), vec3(1.5)) * 0.72 + vec3(0.07, 0.002, 0.006);
  vec3 result = mix(below, under,
    lightness() * (1. - smoothstep(-0.03, 0.004, edge + base)));

  for (uint coat = 0u; coat < 4u; coat++) {
    uint l = layer + coat * 10u;
    float wander = 0.055 * (fbm(p * 4., l) - 0.5) + 0.022 * (fbm(p * 30., l + 5u) - 0.5);
    float cover = 1. - smoothstep(-0.022, 0.008, edge + wander + 0.007 * float(coat));
    // Wide strokes, mostly sideways, leave each coat thin in places.
    float strokes = fbm(vec2(p.x * 4., p.y * 18.) + 3. * fbm(p * 2., l + 6u), l + 7u);
    float cloud = fbm(p * 2.2, l + 8u) - 0.5;
    float thickness = clamp(0.5 + 1.9 * (strokes - 0.5) + 0.8 * cloud, 0.08, 0.95);
    // The first coats are deep and the last one is bright, so the field glows from within.
    // A power deepens the hue: yellow turns to orange in the shade, and not to olive.
    float tone = 0.58 + 0.16 * float(coat) + 1.3 * cloud;
    vec3 pigment = pow(rich(color, 1.08), vec3(1. + 0.7 * max(1. - tone, 0.))) * (0.6 + 0.42 * tone);
    result = mix(result, pigment, cover * thickness);
  }

  // On a light ground, traces of the drawing remain. Graphite shines on dark paint.
  vec3 graphite = mix(vec3(0.095, 0.068, 0.08), vec3(0.05, 0.04, 0.045),
    smoothstep(0.02, 0.12, luminance(color)));
  float strength = mix(0.85, 0.6, smoothstep(0.2, 0.5, luminance(color)));
  return mix(result, graphite, strength * lightness() * pencil(p, low, high, layer + 50u));
}

void main() {
  vec2 p = v_position / min(size.x, size.y);
  vec2 far = size / min(size.x, size.y);

  // The ground is stained, darker towards the edges of the canvas.
  vec2 border = min(p, far - p);
  float stain = fbm(p * 3., 100u) + 0.5 * fbm(vec2(p.x * 9., p.y * 4.), 110u);
  vec3 color = rich(ground, 1.1) * mix(0.3 + 0.65 * stain, 0.8 + 0.27 * stain, lightness());
  color *= mix(mix(0.7, 0.9, lightness()), 1., smoothstep(0., 0.09, min(border.x, border.y)));

  float side = 0.075;
  float gap = 0.014;
  color = field(color, upper, p, vec2(side, gaps.x * far.y + gap), far - vec2(side, 0.065), 200u);
  color = field(color, middle, p, vec2(side + 0.012, gaps.y * far.y + gap),
    vec2(far.x - side - 0.012, gaps.x * far.y - gap), 300u);
  color = field(color, lower, p, vec2(side, 0.07), vec2(far.x - side, gaps.y * far.y - gap), 400u);

  // The weave of the canvas shows through the thin paint.
  float weave = noise(p * vec2(420., 90.), 500u) + noise(p * vec2(90., 420.), 510u) - 1.;
  color *= 1. + 0.09 * weave;

  frag = vec4(color, 1.);
}
