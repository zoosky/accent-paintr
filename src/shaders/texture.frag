#version 400

out vec4 frag;

uniform sampler2DMS texture_in;
uniform int samples;
uniform float window_width;
uniform float window_height;

void main() {
  ivec2 size = textureSize(texture_in);
  vec2 texels_per_pixel = vec2(size) / vec2(window_width, window_height);
  // The first row of the texture is the top one, but the window starts at the bottom.
  vec2 pixel = vec2(floor(gl_FragCoord.x), window_height - 1. - floor(gl_FragCoord.y));

  // The mean of the texels under this pixel. If there are many, a grid of 8 by 8 is enough.
  ivec2 start = ivec2(floor(pixel * texels_per_pixel));
  ivec2 count = clamp(ivec2(round(texels_per_pixel)), 1, 8);
  vec3 sum = vec3(0.);
  for (int y = 0; y < count.y; y++) {
    for (int x = 0; x < count.x; x++) {
      ivec2 texel = start + ivec2(vec2(x, y) * max(texels_per_pixel / vec2(count), 1.));
      // The window may have more samples than the texture.
      sum += texelFetch(texture_in, min(texel, size - 1), gl_SampleID % samples).rgb;
    }
  }
  // The color is already multiplied by its opacity. The window is not transparent.
  frag = vec4(sum / float(count.x * count.y), 1.);
}
