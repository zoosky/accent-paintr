#version 400

uniform uint seed;
uniform vec2 size;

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
  for (int i = 0; i < 6; i++) {
    sum += strength * noise(p, layer + uint(i));
    p = mat2(1.6, 1.2, -1.2, 1.6) * p;
    strength *= 0.5;
  }
  return sum;
}

vec3 srgb(int hex) {
  vec3 c = vec3((hex >> 16) & 255, (hex >> 8) & 255, hex & 255) / 255.;
  return pow(c, vec3(2.2));
}

// Covers `below` with `color` where `height` exceeds `level`, with a smooth edge.
vec3 layer(vec3 below, vec3 color, float height, float level) {
  float edge = max(fwidth(height), 1e-5);
  return mix(below, color, smoothstep(level - edge, level + edge, height));
}

void main() {
  vec2 p = vec2(v_position.x, size.y - v_position.y) / min(size.x, size.y) * 2.2;

  // Bend the plane twice, so that the bands fold into currents.
  vec2 q = vec2(fbm(p, 0u), fbm(p + 5.2, 10u));
  vec2 r = vec2(fbm(p + 3.2 * q + 1.7, 20u), fbm(p + 3.2 * q + 8.3, 30u));
  float water = fbm(p + 3. * r, 40u);
  float land = fbm(p * 0.8 + 2.2 * q + 2. * r, 50u);

  vec3 color = srgb(0x12263a);
  color = layer(color, srgb(0x1d4e63), water, 0.38);
  color = layer(color, srgb(0x2f8f8b), water, 0.45);
  color = layer(color, srgb(0x9fd3c0), water, 0.52);
  color = layer(color, srgb(0xf4ead2), water, 0.575);

  color = layer(color, srgb(0xf2b45a), land, 0.565);
  color = layer(color, srgb(0xe4633f), land, 0.61);
  color = layer(color, srgb(0x8c2f45), land, 0.675);

  // Shade along the currents, so that the flat colors keep some depth.
  color *= 0.86 + 0.28 * r.x;

  frag = vec4(color, 1.);
}
