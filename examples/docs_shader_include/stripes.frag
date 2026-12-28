#version 400

#include "wave.frag"

uniform float scale;

in vec2 v_position;
in vec4 v_color;

out vec4 frag;

void main() {
  vec2 pos = v_position / scale;

  frag = vec4(v_color.rgb * wave(pos.x, 64.), v_color.a);
}
