#version 400

uniform vec2 start;
uniform vec2 end;
// Above 0 for circles around `start`.
uniform float radius;
uniform int count;
// Each has 4 colors, multiplied with their opacity.
uniform mat4 colors_0;
uniform mat4 colors_1;
uniform mat4 colors_2;
uniform mat4 colors_3;
uniform mat4 places;

in vec2 v_position;

out vec4 frag;

vec4 color(int i) {
  if (i < 4) { return colors_0[i]; }
  if (i < 8) { return colors_1[i - 4]; }
  if (i < 12) { return colors_2[i - 8]; }
  return colors_3[i - 12];
}

float place(int i) {
  return places[i / 4][i % 4];
}

void main() {
  vec2 line = end - start;
  float t = 1.;
  if (radius > 0.) {
    t = length(v_position - start) / radius;
  } else if (dot(line, line) > 0.) {
    t = dot(v_position - start, line) / dot(line, line);
  }

  vec4 mixed = color(0);
  for (int i = 1; i < count; i++) {
    float before = place(i - 1);
    float after = place(i);
    if (t >= after) {
      mixed = color(i);
    } else if (t > before) {
      mixed = mix(color(i - 1), color(i), (t - before) / (after - before));
    }
  }
  frag = mixed.a > 0. ? vec4(mixed.rgb / mixed.a, mixed.a) : vec4(0.);
}
