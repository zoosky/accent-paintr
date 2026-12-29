#version 400

out vec4 frag;

uniform sampler2DMS texture_in;
uniform int samples;
// Where the picture is in the window, from the top left.
uniform int left;
uniform int top;
uniform int width;
uniform int height;
uniform int window_height;

void main() {
  // The first row of the texture is the top one, but the window starts at the bottom.
  ivec2 pixel = ivec2(gl_FragCoord.x, window_height - 1 - int(gl_FragCoord.y)) - ivec2(left, top);
  if (pixel.x < 0 || pixel.y < 0 || pixel.x >= width || pixel.y >= height) {
    // The space around the picture.
    frag = vec4(vec3(0.05), 1.);
    return;
  }
  ivec2 size = textureSize(texture_in);
  vec2 texels_per_pixel = vec2(size) / vec2(width, height);

  // The mean of the texels under this pixel. If there are many, a grid of 8 by 8 is enough.
  ivec2 start = ivec2(floor(vec2(pixel) * texels_per_pixel));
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
