#version 400

out vec4 frag;

uniform sampler2DMS texture_in;
uniform int samples;

void main() {
  ivec2 texel = ivec2(floor(gl_FragCoord.x), floor(gl_FragCoord.y)); 
  // The window may have more samples than the texture.
  vec4 color = texelFetch(texture_in, texel, gl_SampleID % samples);
  // Its color is already multiplied by its opacity. The window is not transparent.
  frag = vec4(color.rgb, 1.);
}