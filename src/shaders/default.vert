#version 400

uniform float _accent_paintr_width;
uniform float _accent_paintr_height;
uniform float _accent_paintr_height_sign;

in vec2 vpos;
in vec4 vcol;

out vec4 v_color;
// The position in the painting in output pixels, from the bottom left. Unlike gl_FragCoord, it is
// the same in the window and in files.
out vec2 v_position;

vec2 _project_coordinates() {
  vec2 tmp = vpos;
  tmp.y = _accent_paintr_height - tmp.y;
  return vec2(tmp.x / _accent_paintr_width * 2. - 1., _accent_paintr_height_sign * (tmp.y / _accent_paintr_height * 2. - 1.));
}

void main() {
  gl_Position = vec4(_project_coordinates(), 0., 1.);
  v_color = vcol;
  v_position = vpos;
}