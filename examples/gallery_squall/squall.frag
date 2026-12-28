#version 400

uniform uint seed;
uniform vec2 size;

in vec2 v_position;

out vec4 frag;

const float HORIZON = -0.13;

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

// Layered noise around 0, roughly from -1 to 1.
float fbm(vec2 p, uint layer) {
  float sum = 0.;
  float strength = 1.;
  for (int i = 0; i < 5; i++) {
    sum += strength * (noise(p, layer + uint(i)) - 0.5);
    p = mat2(1.6, 1.2, -1.2, 1.6) * p;
    strength *= 0.5;
  }
  return sum * 1.3;
}

vec3 hex(int c) {
  return vec3((c >> 16) & 255, (c >> 8) & 255, c & 255) / 255.;
}

mat2 turn(float angle) {
  return mat2(cos(angle), sin(angle), -sin(angle), cos(angle));
}

vec2 sun() {
  return vec2(mix(0.02, 0.16, hash(ivec2(1), 90u)), HORIZON + mix(0.09, 0.15, hash(ivec2(2), 90u)));
}

// Bends the plane into one wide, slow vortex around the light.
vec2 vortex(vec2 p) {
  vec2 d = p - sun();
  return turn(1.5 * exp(-length(d) * 2.4)) * d;
}

vec3 sky(vec2 p) {
  vec2 d = p - sun();
  vec2 v = vortex(p);
  // Wide veils that lean with the wind.
  vec2 q = turn(-0.45) * v;
  float veil = fbm(q * vec2(1.5, 3.6) + 0.7 * fbm(q * 2.3, 10u), 0u);
  float wisps = fbm(q * vec2(2.5, 11.) + veil, 20u);

  // The light spreads further upwards than sideways.
  float far = length(d * vec2(1., 0.78)) + 0.16 * veil + 0.05 * wisps;
  vec3 color = hex(0xfffbea);
  color = mix(color, hex(0xfbeeb9), smoothstep(0.02, 0.14, far));
  color = mix(color, hex(0xf2d58a), smoothstep(0.1, 0.27, far));
  color = mix(color, hex(0xdfb27c), smoothstep(0.22, 0.42, far) * 0.8);
  color = mix(color, hex(0xb9ada0), smoothstep(0.34, 0.58, far) * 0.85);
  color = mix(color, hex(0x7f8c98), smoothstep(0.5, 0.85, far) * 0.9);

  // A patch of clear, pale blue, high up.
  float clear = smoothstep(0.1, 0.45, fbm(q * vec2(1.7, 2.6) + 4., 30u) + 0.5 * (p.y - 0.1));
  color = mix(color, hex(0xa9c0cb), clear * smoothstep(0.24, 0.5, far) * 0.75);

  // A bank of rain and smoke that comes in from one side.
  float rain = -p.x * 0.95 + (p.y - 0.12) * 0.45 + 0.55 * veil + 0.16 * wisps;
  color = mix(color, hex(0x6d5a50), smoothstep(0.2, 0.62, rain) * 0.78);
  color = mix(color, hex(0x3f3a40), smoothstep(0.42, 0.9, rain) * 0.7);
  return color;
}

vec3 sea(vec2 p) {
  float depth = max(HORIZON - p.y, 0.) / 0.5;
  vec2 d = p - sun();
  // Swells that get longer and taller towards the viewer.
  vec2 plane = vec2(d.x / (0.45 + depth), 1.6 * log(0.12 + depth));
  plane.y += 0.35 * plane.x + 0.12 * sin(plane.x * 5. + 3. * hash(ivec2(4), 90u));
  float swell = fbm(plane * vec2(1.5, 2.6) + 0.35 * fbm(plane * 2.5, 45u), 40u);
  float chop = fbm(plane * vec2(3., 9.) + 0.8 * swell, 50u);

  // Near the horizon the water has the color of the air.
  vec3 air = sky(vec2(p.x, 2. * HORIZON - p.y + 0.05 * swell));
  vec3 water = mix(hex(0xb5a683), hex(0x7a7560), smoothstep(0., 0.6, depth + 0.35 * swell));
  water = mix(water, hex(0x443f3a), smoothstep(0.35, 1.05, depth + 0.5 * swell + abs(d.x) * 0.5));
  vec3 color = mix(air, water, smoothstep(-0.05, 0.5, depth + 0.12 * swell) * 0.88);

  // The light lies on the water in a broken path.
  float path = exp(-pow(abs(d.x + 0.05 * swell) / (0.045 + 0.13 * depth), 1.6));
  color = mix(color, hex(0xfdebb4), path * smoothstep(-0.35, 0.35, chop + 0.15) * (0.9 - 0.45 * depth));
  // Foam, dragged over the crests with a dry brush.
  float foam = smoothstep(0.22, 0.8, chop + 0.5 * swell) * smoothstep(0.08, 0.4, depth);
  return mix(color, hex(0xe9e3d0), foam * 0.7);
}

// How far `p` is inside the quadrilateral a, b, c, d (counterclockwise); negative outside.
float inside(vec2 p, vec2 a, vec2 b, vec2 c, vec2 d) {
  vec2 e = b - a, f = c - b, g = d - c, h = a - d;
  return min(
    min(dot(p - a, normalize(vec2(-e.y, e.x))), dot(p - b, normalize(vec2(-f.y, f.x)))),
    min(dot(p - c, normalize(vec2(-g.y, g.x))), dot(p - d, normalize(vec2(-h.y, h.x)))));
}

// Covers `color` with a boat that is hardly more than a stain. `lost` is how much of it the mist
// has taken.
vec3 boat(vec3 color, vec2 p, vec2 at, float scale, float lean, float lost) {
  vec2 b = (p - at) / scale;
  // Rough edges: the paint was moved while it was wet.
  b += 0.09 * vec2(fbm(b * 2.2, 60u), fbm(b * 2.2, 65u)) + 0.03 * vec2(fbm(b * 9., 70u), 0.);
  float soft = 0.05 + 0.12 * lost;
  float strength = 1. - lost;

  // A smeared reflection.
  float down = -b.y;
  float under = smoothstep(0.42, 0.1, abs(b.x + 0.2 * fbm(vec2(b.x, b.y * 5.), 75u)) + 0.16 * down);
  under *= smoothstep(0., 0.1, down) * exp(-down * 1.5);
  color = mix(color, hex(0x4a3b35), under * 0.6 * strength);

  b = turn(lean) * b;
  // The sails stand against the light, and thin out towards the top.
  float main = inside(b, vec2(-0.42, 0.16), vec2(0.1, 0.13), vec2(0.07, 1.02), vec2(-0.2, 0.86));
  float jib = inside(b, vec2(0.14, 0.17), vec2(0.5, 0.2), vec2(0.13, 0.84), vec2(0.12, 0.83));
  float thin = 0.9 - 0.5 * smoothstep(0.35, 1., b.y) + 0.35 * fbm(b * vec2(5., 1.6), 80u);
  vec3 cloth = mix(hex(0x74452c), hex(0xb67c45), smoothstep(0.1, 0.9, b.y + 0.4 * b.x));
  color = mix(color, cloth, smoothstep(-soft, soft, main) * thin * strength);
  color = mix(color, hex(0xd9b27a), smoothstep(-soft, soft, jib) * thin * 0.75 * strength);

  float hull = inside(b, vec2(-0.42, -0.1), vec2(0.4, -0.1), vec2(0.62, 0.15), vec2(-0.56, 0.12));
  color = mix(color, hex(0x2b211f), smoothstep(-soft, soft * 0.7, hull) * 0.95 * strength);
  // One touch of red, as Turner liked it.
  float red = length((b - vec2(-0.2, 0.17)) * vec2(1., 1.6));
  return mix(color, hex(0xa8321f), smoothstep(0.09, 0.03, red) * 0.8 * strength * strength);
}

vec3 scene(vec2 p) {
  // The horizon is lost in the mist.
  float edge = p.y - HORIZON + 0.02 * fbm(p * vec2(3., 9.), 85u);
  vec3 color = mix(sea(p), sky(p), smoothstep(-0.045, 0.045, edge));

  float side = mix(-0.24, -0.17, hash(ivec2(3), 90u));
  color = boat(color, p, vec2(0.33, HORIZON + 0.005), 0.06, 0.05, 0.62);
  color = boat(color, p, vec2(side + 0.2, HORIZON + 0.004), 0.045, -0.06, 0.74);
  color = boat(color, p, vec2(side, HORIZON - 0.045), 0.19, -0.13, 0.12);

  // Spray in front of the boats.
  float spray = smoothstep(0.12, 0.6, fbm(p * vec2(2.4, 6.) + 9., 95u) + 0.25);
  return mix(color, hex(0xe6d9bb), spray * exp(-pow((p.y - HORIZON + 0.05) / 0.06, 2.)) * 0.55);
}

// The direction in which the paint was dragged.
vec2 stroke(vec2 p) {
  vec2 d = p - sun();
  float angle = fbm(p * 2.6, 100u) * 1.5;
  vec2 around = normalize(vec2(-d.y, d.x) + 1e-4) * sign(d.x + 1e-4);
  vec2 wind = turn(0.35) * vec2(1., 0.);
  vec2 air = normalize(mix(wind, around, 0.35) + 1e-4);
  vec2 along = mix(vec2(1., 0.), air, smoothstep(-0.05, 0.12, p.y - HORIZON));
  return turn(angle * 0.7) * along;
}

void main() {
  vec2 p = (v_position - 0.5 * size) / min(size.x, size.y);
  vec2 along = stroke(p);
  vec2 across = vec2(-along.y, along.x);

  // Paint of different thickness was dragged by different amounts.
  float air = smoothstep(-0.04, 0.1, p.y - HORIZON);
  vec2 q = turn(-0.28 * air) * p + 0.02 * fbm(p * 4., 105u);
  float bristle = fbm(q * vec2(7., 60.), 110u);
  float patches = fbm(p * 7., 115u);

  // Soften along the stroke, so that shapes melt but keep some edge across it.
  vec3 color = vec3(0.);
  float total = 0.;
  for (int i = -5; i <= 5; i++) {
    float t = float(i) / 5.;
    float weight = exp(-2. * t * t);
    vec2 drag = along * t * (0.011 + 0.012 * patches) + across * 0.004 * bristle;
    color += weight * scene(p + drag);
    total += weight;
  }
  color /= total;

  // Dry scumbles of light paint, mostly around the sun.
  float light = exp(-length((p - sun()) * vec2(1., 0.8)) * 3.);
  float scumble = smoothstep(0., 1.1, bristle + 0.9 * patches) * smoothstep(0.25, 0.9, light);
  color = mix(color, hex(0xfffdf2), scumble * 0.6);

  // Thick paint catches the light, and the canvas shows where it is thin.
  float relief = bristle * (0.35 + light) + 0.4 * patches;
  color *= 1. + 0.11 * relief;
  float grain = noise(v_position / min(size.x, size.y) * 800., 120u) - 0.5;
  color += 0.035 * grain;

  // Old varnish: slightly warmer and darker towards the corners.
  color *= mix(vec3(1.), vec3(0.8, 0.74, 0.66), smoothstep(0.42, 0.95, length(p * vec2(1.1, 0.95))));

  frag = vec4(pow(clamp(color, 0., 1.), vec3(2.2)), 1.);
}
