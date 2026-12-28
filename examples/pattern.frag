#version 400

uniform vec3 color;
uniform float scale;
uniform float height;
uniform float width;

in vec2 v_position;

out vec4 frag;

void main() {
  vec2 pos = v_position / scale;

  vec3 white = vec3(1., 1., 1.);

  frag = vec4(0., mix(white, color, pos.x / width).xy, 1.);
}