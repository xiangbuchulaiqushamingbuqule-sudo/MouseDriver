#version 330 core

uniform sampler2D uSrc;
uniform vec2 uStep;
uniform float uRadius;
uniform float uSigma;
in vec2 vUv;
out vec4 outColor;
const int R = 280;

float gaussianWeight(float x) {
  // Fade in the outermost tap as the radius crosses a texel boundary.
  float z = x / uSigma;
  return exp(-0.5 * z * z) * clamp(uRadius - x + 1.0, 0.0, 1.0);
}

void main() {
  vec3 acc = texture(uSrc, vUv).rgb;
  float sum = 1.0;
  for (int i = 1; i <= R; i += 2) {
    float x = float(i);
    if (x >= uRadius + 1.0) break;
    float a = gaussianWeight(x);
    float b = gaussianWeight(x + 1.0);
    float weight = a + b;
    // Linear filtering combines two neighbouring Gaussian taps into one fetch.
    vec2 offset = uStep * (x + b / max(weight, 1e-20));
    acc += (texture(uSrc, vUv + offset).rgb + texture(uSrc, vUv - offset).rgb) * weight;
    sum += 2.0 * weight;
  }
  outColor = vec4(acc / sum, 1.0);
}