#version 400

out vec4 frag;

uniform sampler2DMS texture_in;
uniform int samples;

void main() {
  ivec2 texel = ivec2(floor(gl_FragCoord.x), floor(gl_FragCoord.y)); 
  // The window may have more samples than the texture.
  frag = texelFetch(texture_in, texel, gl_SampleID % samples);
}