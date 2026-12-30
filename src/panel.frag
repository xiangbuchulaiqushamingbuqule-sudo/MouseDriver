#version 330 core


out vec4 outColor;

uniform vec2  uResolution;        // canvas size, px
uniform float uAspect;            // width / height
uniform float uRadiusPx;
/// 1 = superellipse (continuous-curvature) corners, 0 = circular rounded rectangle.
uniform float uSquircle;

/**
 * Card (secondary surface) geometry.
 *
 * The cards are rounded boxes in p-space that the shader fills with the same acrylic sample
 * as the panel, at a lighter blur and a lower density, so a card reads as a raised surface
 * rather than as a hole. They used to be CSS boxes; drawing them here is what lets the two
 * levels share one material.
 *
 * vec4: (centreX, centreY, halfWidth, halfHeight) in p-space, y-up, panel-local.
 */
#define MAX_CARDS 6
uniform vec4 uCards[MAX_CARDS];
uniform int  uCardCount;
/** Card corner radius, in PIXELS. Converted to p-units per card in the card loop by
 *  dividing by uResolution.y, and capped by the card's own height so a short card keeps a
 *  proportionate radius instead of an oversized one. */
uniform float uCardRadiusPx;
/** The device pixel ratio, so a px value can be converted to p-units.
 *
 *  This exists because the card radius was wrong by a factor of dpr and the symptom was
 *  misalignment rather than a wrong-looking corner. uCardRadiusPx arrives in CSS pixels, but
 *  uResolution is in DEVICE pixels, so "14 / uResolution.y" is 14 device px -- which at dpr
 *  1.5 is only 9.3 CSS px. The card's drawn corner radius and the .card element's CSS 14px
 *  radius then disagreed by ~5px, and because the shader's rectangle and the DOM rectangle
 *  no longer described the same shape, the card surface read as offset from the text on it.
 */
uniform float uDevicePixelRatio;
/** 0 disables the whole nested path, which is the fallback when the cards cannot be
 *  measured (collapsed panel, or a layout that has not settled yet). */
uniform float uCardsEnabled;
/**
 * How much of the panel's height is revealed, in p-space: +0.5 (fully open) down to -0.5
 * (fully closed). Drives the card layer's drawer animation so the collapse is the expand
 * played backwards -- the same clip-path reveal the CSS body has, applied to the shader's
 * cards, from one shared clock.
 */
uniform float uReveal;

uniform sampler2D uBg;
uniform sampler2D uBgCard;   // Gaussian-blurred copy for the card layer
uniform vec2  uBgScale;           // p-space -> background uv
uniform vec2  uBgOffset;
uniform float uBgValid;

/** Diagnostic switch: 1 renders the sampled background verbatim, with no tint, lighting or
 *  alpha shaping. Used by the displacement probe, which encodes coordinates in the
 *  background and reads them back -- any additive term corrupts that readback. */
uniform float uRawSample;

// The material.
//
// Acrylic is what Windows calls the WinUI material: the backdrop is blurred heavily, its
// colours are pushed up so the blur does not read as grey mud, a flat tint sits over it, and
// a fine noise layer keeps large flat areas from banding. There is no refraction.
//
// This file used to implement a second material as well -- a "Liquid Glass" lens with a
// height field, dual-interface refraction, per-channel dispersion and a GGX specular lobe.
// That path has been removed: it was never enabled in a shipped build (GLASS was pinned to
// the CSS fallback, so none of it ever ran), and keeping two materials meant every change had
// to be made twice. What remains is the one material the app actually draws.
//
// 液态玻璃 is NOT that old lens. It is the same acrylic surface plus a refraction LAYER over it,
// selected by 外观 -> 界面效果. Same backdrop, same tint, same cards, same rim -- the only
// addition is the edge lens below (uRefract), which displaces the background sample near the
// silhouette so the panel reads as a thick slab of glass rather than a flat tinted sheet.
//
// How it works, and why it is this shape: a real lens displaces light by an amount that grows
// with the surface slope, so the displacement is strongest just inside the edge and falls to zero
// across a few pixels. The SDF already carries exactly that information -- its gradient points
// toward the edge and its magnitude says how far away the edge is -- so the lens is the gradient
// scaled by a band, and no height field is needed. That is the same reason the rim uses the SDF:
// one signed distance field drives the silhouette, the highlight and now the lens.
//
// It is an approximation, not ray tracing. It does not invert the sample order at the edge, it
// does not disperse per channel, and it does not know where the light is. What it does is give
// the panel a rim that reads as thickness, which is the effect being asked for.
/** Refraction strength for the 液态玻璃 layer. 0 = off (普通效果). */
uniform float uRefract;
uniform float uMaterialMix;
uniform sampler2D uBgNormal;
/* Maximum width of the droplet meniscus in CSS pixels. */
uniform float uZRadius;
uniform float uEnvLum;
/**
 * 1 when WINDOWS is drawing the blur instead of this shader.
 *
 * The compositor blurs whatever is behind the window for free when the window has a system
 * backdrop material (setBackgroundMaterial in main.cjs). In that configuration sampling the
 * desktop here would be wrong twice over: it needs a capture, which is the 330ms stall this
 * replaced, and it would paint a second, frozen copy of the desktop over the live blurred one.
 *
 * So the two modes are exclusive and this uniform is the switch. With it set, the shader draws
 * only what DWM cannot: the tint, the card steps and the hairlines.
 */
uniform float uDwmBackdrop;
/** Added to uBlur when sampling. A mip LOD is relative to the texture it indexes, so a stream
 *  delivered at half the display's resolution reaches the same visual blur one level earlier.
 *  This keeps the material identical whether the backdrop arrives as a 2560px capture or a
 *  1280px video frame. */
uniform float uLodBias;
/** Saturation multiplier applied to the blurred backdrop. Real acrylic boosts saturation
 *  (~1.5) because blurring averages colours toward grey; without it the panel looks like
 *  frosted plastic rather than like Windows acrylic. */
uniform float uSaturation;
/** Noise amplitude, 0..1. Breaks up the banding that a flat tint over a blurred gradient
 *  produces on a dark desktop. */
uniform float uNoise;
/** Density: how much of the panel's own colour sits over the blurred backdrop. This is the
 *  "how dark is it" control.
 *
 *  Deliberately a separate uniform from the CSS tokens. Sharing the value with them was a
 *  bug with a visible symptom: render() adds the envLum term to the value it uploads, and the
 *  sampling code added envLum a second time, so the density came out at 0.74 instead of 0.63
 *  -- and because the body colour is near-black, that read as "the whole app is dark grey".
 *  One uniform, one owner, is what stops that recurring. */
uniform float uDensity;
/** The body colour the density mixes toward. Neutral dark rather than blue-black, so a
 *  blurred colourful desktop keeps its hue instead of turning blue-grey. */
uniform vec3 uBody;

/** Runtime A/B switch for the multi-tap backdrop filter. 1 selects the nine-tap path, 0 the
 *  single-fetch path it replaced.
 *
 *  Kept as a uniform rather than a build-time constant because the only honest way to price a
 *  shader change is to render both versions in the SAME session on the SAME machine: two
 *  builds, two launches and two measurements cannot separate the change from the run-to-run
 *  noise, and the drag-smoothness cost being measured lives in the tail, not the mean. */
uniform float uBlurTaps;

const float PI = 3.14159265359;

// ------------------------------------------------------------ p-space helpers
//
// p-space is (uv - 0.5) * vec2(aspect, 1): one p-unit equals uResolution.y pixels on BOTH
// axes. That isotropy is what keeps the curvature identical on all four sides of a non-square
// panel, and it is why the normal below needs no further aspect correction.
float pxPerUnit() { return uResolution.y; }
float radiusP() { return uRadiusPx / uResolution.y; }

/**
 * FULL half-extents of the silhouette, radius included.
 *
 * sdRoundedBox uses iq's formulation, where the second argument is the half-size of the
 * whole rounded box and the radius is subtracted inside. Passing the box part instead
 * (half-extent minus radius) shrinks the silhouette by the radius on every side -- which
 * silently turned the capsule into a smaller rounded rectangle inset by 45px, leaving the
 * real left and right thirds of the panel discarded.
 */
vec2 halfSizeP() { return vec2(uAspect * 0.5, 0.5); }

// ---------------------------------------------------------------- ch.2  SDF
float sdRoundedBox(vec2 p, vec2 b, float r) {
  vec2 q = abs(p) - b + r;
  return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

/* SUPERELLIPSE ("squircle") SILHOUETTE.

   A normal rounded rectangle joins a circular arc to a straight edge, and the curvature jumps from
   1/r to 0 at the tangent point. The eye reads that discontinuity as a slight crease -- the shape
   looks like a box with its corners filed off rather than a continuously curved surface. Apple's
   continuous corners replace the arc with a superellipse, |x/a|^n + |y/b|^n = 1 with n around 5,
   whose curvature varies smoothly from the corner into the flat side.

   IMPORTANT: the superellipse is applied to the CORNER BOX ONLY, not to the whole panel.
   Normalising by the panel half-size turns the entire silhouette into a superellipse -- the
   long sides bulge outwards and the panel stops being a rectangle with soft corners. The
   shape here keeps the straight edges exactly where sdRoundedBox puts them and only replaces
   the corner arc, which is what "continuous corners" actually means.

   In the corner box the curve is |x/r|^n + |y/r|^n = 1, which meets both straight edges
   tangentially, so there is no curvature jump and no crease.

   The result is a signed distance in p-units. f is a normalised implicit function, so it is
   divided by its own gradient: without that the antialiasing band would be several pixels
   wide near the diagonal and sub-pixel near the axes.

   WHY n IS 3 AND NOT APPLE'S 5. The exponent controls how tightly the curve hugs the
   corner box: higher n = closer to a square corner. n=5 is what a phone icon uses, and it
   works there because the corner radius is a fifth of the icon -- the corner region IS the
   shape. On a 30px corner in a 640px-tall panel the same n=5 leaves the curve within 4px of
   the box, so the panel reads as a rectangle with the corners clipped, not as a soft
   surface: measured 10px of inset at dy=1 where a circular arc gives 22px. n=3 keeps the
   curvature continuous (that is the whole point -- no crease at the tangent point) while
   staying visibly round at the radii this UI actually uses. */
float sdSquircle(vec2 p, vec2 b, float r) {
  vec2 q = abs(p) - b + r;          // q > 0 inside the corner box, as in sdRoundedBox
  // Straight edges and the box interior are identical to the circular version.
  if (q.x <= 0.0 || q.y <= 0.0) {
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
  }
  const float n = 3.0;
  vec2 c = q / max(r, 1e-6);        // 0..1 across the corner box
  float cn = max(pow(c.x, n) + pow(c.y, n), 1e-12);
  float f = pow(cn, 1.0 / n);       // 1.0 on the curve, < 1 inside, > 1 outside
  // |grad_c f| for f = (x^n + y^n)^(1/n). Evaluated analytically rather than by finite
  // differences: two pow() calls, no branches, and the band stays one pixel wide.
  float g = pow(cn, 1.0 / n - 1.0);
  vec2 grad = g * pow(max(c, vec2(1e-6)), vec2(n - 1.0));
  float gl = max(length(grad), 1e-4);
  return (f - 1.0) * r / gl;
}

/* Squircle corner, faded out as the radius approaches the half-extent.

   A superellipse corner assumes the corner box fits inside the shape. When r reaches
   min(b) the two corner boxes meet and start to overlap, and the same formula turns the
   ends of a capsule into nearly square corners -- measured 17px of inset where a semicircle
   needs 37px. A capsule end is a semicircle by definition, so there is nothing to make
   "continuous" there: the arc IS the whole end.

   So the effect is blended in by how much room the corner has. Collapsed the panel is a
   capsule (r == h/2, weight 0, exact semicircles); expanded it is a tall rectangle with a
   30px radius (weight 1, full continuous corners). Blending two implicit functions is not a
   true distance field, but both are zero on their own boundary and the band that matters is
   one pixel wide, so the interpolated curve is the one that gets drawn.

   THE BLEND MUST BE SMOOTH IN THE PARAMETER, not just in space. smoothstep over a 0.25-wide
   band means the weight is 0 for the first third of the transition and 1 for the last third,
   with all the shape change crammed into the middle quarter. During a 460ms animation the
   corner visibly "snaps" from capsule to squircle somewhere in the middle -- that is the
   unsmooth part, not the frame rate and not the easing.

   So the band is wide: the weight ramps across the ENTIRE range from r == room (capsule) down
   to r == 0.4 * room. Both ends are exact, the middle is a gradual morph, and because the
   panel spends most of the animation at r/room between 0.07 and 0.5 the shape changes
   continuously for the whole 460ms instead of in one 60ms window. */
float sdCorner(vec2 p, vec2 b, float r) {
  float circ = sdRoundedBox(p, b, r);
  float room = min(b.x, b.y);
  // t = 1 means the corner box fills the whole half-extent (a capsule end); t = 0 means the
  // corner is small relative to the shape and a superellipse is unambiguously correct.
  float t = clamp(r / max(room, 1e-6), 0.0, 1.0);
  // Wide band, and the right way round: weight 0 at t = 1 (capsule), 1 at t <= 0.35.
  float k = 1.0 - smoothstep(0.35, 1.0, t);
  if (k <= 0.0) return circ;
  if (k >= 1.0) return sdSquircle(p, b, r);
  return mix(circ, sdSquircle(p, b, r), k);
}

float panelDistance(vec2 p, vec2 halfSize, float radius) {
  return uSquircle > 0.5 ? sdCorner(p, halfSize, radius) : sdRoundedBox(p, halfSize, radius);
}

vec2 panelOutward(vec2 p, vec2 halfSize, float radius, float pixel) {
  // Follow the rendered contour even while it blends between two corner shapes.
  vec2 dx = vec2(pixel, 0.0);
  vec2 dy = vec2(0.0, pixel);
  vec2 gradient = vec2(
    panelDistance(p + dx, halfSize, radius) - panelDistance(p - dx, halfSize, radius),
    panelDistance(p + dy, halfSize, radius) - panelDistance(p - dy, halfSize, radius)
  );
  // Attenuate the offset where opposing edges meet and the gradient vanishes.
  return gradient / max(length(gradient), pixel * 0.5);
}

float cardDistance(vec2 p, vec2 halfSize, float radius) {
  return uSquircle > 0.5 ? sdCorner(p, halfSize, radius) : sdRoundedBox(p, halfSize, radius);
}

// ------------------------------------------------------------- background
vec3 proceduralBg(vec2 uv) {
  // Used only when no capture has arrived yet, so the material still reads as glass instead
  // of black. Deliberately low contrast: it must not be mistaken for content.
  vec3 a = vec3(0.055, 0.070, 0.105);
  vec3 b = vec3(0.150, 0.120, 0.190);
  float t = clamp(uv.y * 0.7 + uv.x * 0.3, 0.0, 1.0);
  return mix(a, b, t);
}

/** Declared here, defined below, because sampleBg needs it and it is not a uniform. */
float hash21(vec2 p);

/* The 液态玻璃 refraction layer: an edge lens.
 *
 * Takes the signed distance to the silhouette and returns how far to displace the background
 * sample, in p-units. Zero everywhere except a band inside the edge, where it peaks.
 *
 * The band is measured from the SDF, so it follows the rounded corners and the collapse radius
 * animation for free -- there is no second geometry to keep in sync. Displacement points INWARD
 * (away from the edge), which is what a convex surface does: it pushes the image away from the
 * rim, so the edge reads as the thick part of a lens and the centre stays put.
 *
 * Width and strength are deliberately small. The lens is a few pixels wide, not a wide ring:
 * past that the panel stops reading as glass and starts reading as a magnifying border, and the
 * displaced sample stops lining up with the rim drawn on top of it.
 */
/* The 液态玻璃 refraction layer: an edge lens driven by the silhouette's own normal.
 *
 * A real lens displaces light along the surface NORMAL, by an amount that grows with how far the
 * surface is from flat. Both of those come out of the SDF for free:
 *
 *   normal     the gradient of the SDF. On a straight edge it points straight out; around a
 *              corner it points radially, which is what makes the CORNERS refract as arcs rather
 *              than as two straight bands meeting at a right angle. This is what the previous
 *              axis-based version got wrong: it picked one of x/y, so a corner showed a kink.
 *
 *   thickness  the signed distance itself. -sdf is how far this fragment is from the edge, so a
 *              band measured in ABSOLUTE p-units off the SDF is a constant physical width whether
 *              the panel is collapsed (91px) or expanded (939px). Measuring it as a fraction of
 *              the half-extent -- which is what this used to do -- made the band 27px when
 *              collapsed and 282px when expanded, a 10x swing, which is exactly the
 *              "展开之后折射区域宽度还不一样" that was reported.
 *
 * The displacement points INWARD (against the normal), which is what a convex surface does: the
 * image is pushed away from the rim, so the rim reads as the thick part of a slab and the centre
 * is left alone.
 *
 * It is still an approximation, not ray tracing: no per-channel dispersion, no inverted sample
 * order at the rim, no knowledge of where the light actually is.
 */
/* The 液态玻璃 refraction layer: an edge lens driven by the silhouette's own normal.
 *
 * A real lens displaces light along the surface NORMAL, by an amount that grows with how far the
 * surface is from flat. Both of those come out of the SDF for free:
 *
 *   normal     the gradient of the SDF. On a straight edge it points straight out; around a
 *              corner it points radially, which is what makes the CORNERS refract as arcs rather
 *              than as two straight bands meeting at a right angle. This is what an axis-based
 *              version got wrong: it picked one of x/y, so a corner showed a kink.
 *
 *   thickness  the signed distance itself. -sdf is how far this fragment is from the edge, so a
 *              band measured in ABSOLUTE units off the SDF is a constant physical width whether
 *              the panel is collapsed (91px) or expanded (939px). Measuring it as a fraction of
 *              the half-extent made the band 27px when collapsed and 282px when expanded, a 10x
 *              swing, which is exactly the "展开之后折射区域宽度还不一样" that was reported.
 *
 * The displacement points INWARD (against the normal), which is what a convex surface does: the
 * image is pushed away from the rim, so the rim reads as the thick part of a slab and the centre
 * is left alone.
 *
 * It is still an approximation, not ray tracing: no per-channel dispersion, no inverted sample
 * order at the rim, no knowledge of where the light actually is.
 */
// Local cross-section in the outward/height plane. The flat faces are
// z = +/-1 for x <= 0. The rounded wall is x^3 + |z|^3 = 1 for x >= 0.
// This profile meets the flats tangentially with zero curvature at the joins.
vec2 glassSectionPoint(float depth) {
  float x = 1.0 - depth;
  return vec2(x, pow(max(0.0, 1.0 - x * x * x), 1.0 / 3.0));
}

vec2 glassSectionNormal(vec2 point, vec2 axes) {
  return normalize(sign(point) * point * point / axes);
}

float glassSectionField(vec2 point) {
  float x = max(0.0, point.x);
  float z = abs(point.y);
  return x * x * x + z * z * z - 1.0;
}

float traceGlassSection(vec2 entry, vec2 normal, vec2 axes, float index) {
  vec2 ray = refract(vec3(0.0, 0.0, -1.0), vec3(normal.x, 0.0, normal.y), 1.0 / index).xz;
  // Parameterize distance in units of half-thickness to keep the solve
  // independent of DPI. The lower plane brackets the exit from the glass.
  vec2 step = ray * (axes.y / axes);
  float exitTime = (-1.0 - entry.y) / step.y;
  vec2 hit = entry + exitTime * step;
  vec2 inwardNormal = vec2(0.0, 1.0);
  if (hit.x > 0.0) {
    float insideTime = 0.0;
    for (int i = 0; i < 12; i++) {
      float mid = 0.5 * (insideTime + exitTime);
      if (glassSectionField(entry + mid * step) > 0.0) exitTime = mid;
      else insideTime = mid;
    }
    exitTime = 0.5 * (insideTime + exitTime);
    hit = entry + exitTime * step;
    inwardNormal = -glassSectionNormal(hit, axes);
  }

  vec2 exitRay = refract(vec3(ray.x, 0.0, ray.y),
                         vec3(inwardNormal.x, 0.0, inwardNormal.y), index).xz;
  float distanceToBackdrop = max(0.0, (hit.y + 1.12) * axes.y);
  return (hit.x - entry.x) * axes.x
       + exitRay.x * distanceToBackdrop / max(0.02, -exitRay.y);
}

vec3 sampleBg(vec2 p) {
  vec2 uv = p * uBgScale + uBgOffset;
  if (uBgValid < 0.5) return proceduralBg(uv);
  return texture(uBg, uv).rgb;
}

vec3 sampleRefractedBg(vec2 p, vec2 radiusUV) {
  vec2 uv = p * uBgScale + uBgOffset;
  if (uBgValid < 0.5) return proceduralBg(uv);
  // Four bilinear samples approximate a narrow separable Gaussian.
  return 0.25 * (
    texture(uBg, uv + radiusUV).rgb +
    texture(uBg, uv - radiusUV).rgb +
    texture(uBg, uv + vec2(radiusUV.x, -radiusUV.y)).rgb +
    texture(uBg, uv + vec2(-radiusUV.x, radiusUV.y)).rgb
  );
}

// ---------------------------------------------------------------- acrylic

/** Cheap value noise, for the acrylic grain.
 *
 *  Not a texture: a 2D hash is a few instructions and needs no extra sampler, and the grain
 *  only has to break up banding -- it is not a material feature anyone should be able to see
 *  as a pattern. Hash constants are the usual sin-fract ones, chosen because they behave well
 *  at the screen coordinates this is fed (0..2560), where a smaller multiplier starts showing
 *  visible diagonal structure. */
float hash21(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

/** Saturation adjust around luminance. Used to undo the grey that blurring produces. */
vec3 saturate3(vec3 c, float s) {
  float l = dot(c, vec3(0.2126, 0.7152, 0.0722));
  return mix(vec3(l), c, s);
}

/**
 * A card's density: 30% MORE than the panel behind it, by construction.
 *
 * The card is a raised surface, so it has to read as a step up in body colour. The step has
 * been written three different ways in this file's history and each was wrong in the same
 * direction -- they did not track the slider:
 *
 *   uDensity * 0.55          a card at density 0.42 was 0.23, LESS than the panel's 0.42 --
 *                            the "raised" surface was lighter than the surface it sat on
 *   uDensity * 0.55 + 0.22   0.45 against 0.42, a 7% step, and at the top of the slider it
 *                            inverted again: 0.69 against 0.85
 *
 * Both were multiplicative guesses at a relationship that is defined relatively: the card is
 * meant to be a fixed proportion denser than the panel. So it is written as exactly that, and
 * the proportion is one place to change.
 *
 * Clamped below the tint's own ceiling (uDensity tops out at 0.85) so the step survives at full
 * density rather than saturating into a flat rectangle.
 */
float cardDensityF() {
  // 1.72 == "72% more than the background layer": the original 30%, plus a further 10%, plus a
  // further 20% (1.43 * 1.2 = 1.716, rounded).
  //
  // Read the number as a proportion of the PANEL's density, not as a percentage of the card's
  // own: the card is 1.72x the slab behind it, which is 72 points of contrast between one
  // surface and the one it sits on. A lower cap (0.95) was tried and it silently ate the
  // relationship it exists to express -- past that point the card could no longer hold the
  // ratio and the step decayed toward zero at the top of the slider. The proportion is the spec,
  // so the cap only guards the mathematical limit of mixing.
  //
  // A FLOOR, because 液态玻璃 runs at uDensity = 0.
  //
  // The slab is deliberately fully transparent there (real glass has no tint), and a pure
  // proportion carried that to the cards as well: density 0 means a card is invisible -- no body,
  // no separation from the panel, nothing but its hairline. On a busy wallpaper the card content
  // then sat directly on sharp desktop with no surface under it, which is the legibility
  // complaint. 0.10 is enough to read as a raised layer while staying far from the acrylic look.
  return clamp(max(uDensity * 1.72, 0.11), 0.0, 1.0);
}

// The acrylic backdrop: heavy blur, saturation lift, tint, grain.
//
// The lod argument is the blur amount, expressed as a mipmap level. It is passed in rather
// than read from the uniform so the cards can use a lighter blur than the slab -- a card sits
// ON the slab, and sampling the same heavily-blurred backdrop for both would make the card
// disappear into the panel behind it.
//
// Ordinary cards share the panel’s Gaussian. Liquid cards use a wider Gaussian.
vec3 acrylicSampleCard(vec2 p, float grain) {
  vec2 uv = p * uBgScale + uBgOffset;
  if (uBgValid < 0.5) return proceduralBg(uv);
  vec3 c;
  if (uMaterialMix <= 0.0) c = texture(uBgNormal, uv).rgb;
  else if (uMaterialMix >= 1.0) c = texture(uBgCard, uv).rgb;
  else c = mix(texture(uBgNormal, uv).rgb, texture(uBgCard, uv).rgb, uMaterialMix);
  c = saturate3(c, uSaturation);
  c = mix(c, uBody, clamp(uDensity * 1.72, 0.0, 1.0));
  c += grain * uNoise * (0.4 + uDensity);
  return c;
}

vec3 acrylicSample(vec2 p, float grain) {
  vec3 c = uBgValid > 0.5 ? texture(uBgNormal, p * uBgScale + uBgOffset).rgb : sampleBg(p);

  // Saturation first: blurring averages neighbouring colours, which desaturates, and the
  // Windows material reads as colourful. Doing this before the density means the tint stays
  // neutral instead of fighting the boost.
  c = saturate3(c, uSaturation);

  // Density. uDensity is uploaded as-is -- the envLum compensation lives in render(), in
  // exactly one place. Adding it here as well is what made the panel read as dark grey.
  c = mix(c, uBody, clamp(uDensity, 0.0, 0.95));

  // Grain, scaled by density so it is strongest where the panel is most opaque (a flat tint
  // bands, a see-through one does not).
  c += grain * uNoise * (0.4 + uDensity);

  return c;
}

// ---------------------------------------------------------------------- main

void main() {
  vec2 uv = gl_FragCoord.xy / uResolution;   // y = 0 at the bottom, i.e. y-up
  vec2 p = (uv - 0.5) * vec2(uAspect, 1.0);

  float r = radiusP();
  vec2 halfSize = halfSizeP();
  // uSquircle selects the silhouette. 1 = Apple-style continuous corners (superellipse), 0 = the
  // original circular rounded rectangle. Kept as a uniform so the two can be compared on screen
  // without a rebuild.
  float sdf = panelDistance(p, halfSize, r);

  // Outside the silhouette there is nothing to draw. The clip-path already discards these
  // fragments, so this is belt-and-braces for the expanded radius animation.
  //
  // This is also the single biggest saving in the shader: discarded fragments never reach a
  // texture fetch, and the panel is a narrow vertical strip, so on a wide window it throws
  // away most of the screen. It has to stay first.
  if (sdf > 0.0) discard;

  // Computed once per fragment rather than once per sample. See acrylicSample().
  float grain = hash21(gl_FragCoord.xy) - 0.5;
  // Stable microtexture, applied to reflected light rather than transmission.
  float frostedLight = 0.93 + grain * 0.20;

  // ------------------------------------------------------------ DWM backdrop mode
  //
  // When Windows is drawing the blur (see setBackgroundMaterial in main.cjs), this shader
  // must NOT sample the desktop: the desktop is already behind the window, blurred by the
  // compositor, and painting a second copy over it would double the tint and freeze the
  // animation. uDwmBackdrop makes that switch explicit rather than inferred.
  //
  // What is left for the shader in this mode is only what DWM cannot do: the surface
  // hierarchy. The slab adds a light tint so text stays legible over an unknown desktop, each
  // card adds its own lighter step, and both keep their hairlines. The result composites over
  // DWM's blurred desktop, which is live and excludes every window above the panel.
  vec3 col;
  float alpha;
  if (uDwmBackdrop > 0.5) {
    // A slight body tint, and a slight grain: DWM's blur is smooth, and a perfectly flat tint
    // over it bands on a dark desktop exactly as it would over a sampled one.
    col = mix(vec3(0.0), uBody, clamp(uDensity * 0.55, 0.0, 0.85));
    col += grain * uNoise * 0.5;

    // The cards are drawn the same way as below, but as a lighter step over this tint rather
    // than as a second sample of the desktop.
    if (uCardsEnabled > 0.5) {
      for (int i = 0; i < MAX_CARDS; i++) {
        if (i >= uCardCount) break;
        vec4 card = uCards[i];
        vec2 rel = p - card.xy;
        float cr = min(uCardRadiusPx * uDevicePixelRatio / uResolution.y, min(card.z, card.w));
        // SAME corner curve as the panel. A card is a level of the same surface; giving it a
        // circular corner while the panel is a superellipse puts two different corner
        // languages in one 344px-wide column, which reads as one of them being wrong.
        float csdf = cardDistance(rel, card.zw, cr);
        if (csdf > 0.0) continue;
        float caa = 1.2 / uResolution.y;
        float cover = clamp(-csdf / caa, 0.0, 1.0);
        // A step UP in body colour, so a card reads as a raised surface.
        vec3 ccol = mix(vec3(0.0), uBody, cardDensityF());
        col = mix(col, ccol, cover);
      }
    }

    // Alpha: opaque through the body so the tint is visible, fading at the silhouette edge so
    // the rounded corners are antialiased rather than stair-stepped.
    alpha = clamp(-sdf / (1.2 / uResolution.y), 0.0, 1.0);
    outColor = vec4(col, alpha);
    return;
  }


  float strength = clamp(uRefract, 0.0, 1.25);
  if (strength > 0.001) {
    float dpr = max(1.0, uDevicePixelRatio);
    float pxToPanel = 1.0 / uResolution.y;
    float shortSidePx = min(uResolution.x, uResolution.y);
    float sizeMix = smoothstep(96.0, 440.0, uResolution.y / dpr);
    float insidePx = max(0.0, -sdf * uResolution.y);
    float halfThickness = max(1.0, min(uZRadius * dpr, shortSidePx * 0.17) * strength * 1.25);
    float shoulderWidth = 0.80 * halfThickness;
    vec2 axes = vec2(shoulderWidth, halfThickness);
    float depth = clamp(insidePx / shoulderWidth, 0.0, 1.0);
    vec3 transmission = sampleBg(p);
    vec2 sectionNormal = vec2(0.0, 1.0);
    float transmissionWeight = 1.0;
    vec2 outward = vec2(0.0);
    if (depth < 1.0) {
      // Deep inside a corner the nearest edge switches from one side to
      // the other. Fade the directional optics before that interior crease.
      vec2 edgePx = (halfSize - abs(p)) * uResolution.y;
      float cornerRadiusPx = max(1.0, r * uResolution.y);
      float cornerWeight = 1.0 - smoothstep(0.16, 0.55, abs(edgePx.x - edgePx.y) / cornerRadiusPx);
      float innerCorner = smoothstep(cornerRadiusPx * 0.52, cornerRadiusPx * 0.80, min(edgePx.x, edgePx.y));
      float directionWeight = 1.0 - cornerWeight * innerCorner;
      outward = directionWeight * panelOutward(p, halfSize, r, 1.25 * pxToPanel);
    }
    if (depth < 1.0) {
      sectionNormal = glassSectionNormal(glassSectionPoint(depth), axes);
      // Rays approaching the critical angle sweep across many background pixels
      // in a fraction of a screen pixel. Hold a stable sample in that band
      // and crossfade all wavelengths to reflection over the same distance.
      float sampleDepth = max(depth, 0.075);
      vec2 sampleSection = glassSectionPoint(sampleDepth);
      vec2 sampleNormal = glassSectionNormal(sampleSection, axes);
      float glassOffset = traceGlassSection(sampleSection, sampleNormal, axes, 1.520);
      // Scale the channel separation with the lens displacement and cap it in
      // CSS pixels so a thick wall still produces a narrow colour fringe.
      float dispersion = clamp(glassOffset * 0.085, -1.65 * dpr, 1.65 * dpr);
      transmissionWeight = smoothstep(0.4, max(2.5, 0.10 * shoulderWidth), insidePx);

      vec2 uvNow = p * uBgScale + uBgOffset;
      vec2 room = max(min(uvNow, 1.0 - uvNow) / max(abs(uBgScale), vec2(1e-6)), vec2(1e-6));
      vec2 pixelDirection = outward * pxToPanel / room;
      vec2 blurUV = 0.40 / vec2(textureSize(uBg, 0));
      transmission = vec3(
        sampleRefractedBg(p + room * tanh(pixelDirection * (glassOffset - dispersion)), blurUV).r,
        sampleRefractedBg(p + room * tanh(pixelDirection * glassOffset), blurUV).g,
        sampleRefractedBg(p + room * tanh(pixelDirection * (glassOffset + dispersion)), blurUV).b
      );

    }

    const vec3 luma = vec3(0.2126, 0.7152, 0.0722);
    float brightBackdrop = smoothstep(0.27, 0.95, dot(transmission, luma));
    // Preserve more of the backdrop, with extra density on large panels for legibility.
    float density = mix(0.024, mix(0.11, 0.21, sizeMix), brightBackdrop);
    col = mix(transmission, uBody, density * mix(0.68, 1.0, depth));

    // Approximate a soft reflection on the flat face from nearby desktop light.
    if (uBgValid > 0.5 && depth > 0.55) {
      float step = mix(11.0, 20.0, sizeMix) * dpr * pxToPanel;
      vec2 lightP = p + vec2(0.0, step);
      vec3 faceLight = 0.4 * sampleBg(lightP)
                     + 0.3 * sampleBg(lightP + vec2(step, 0.5 * step))
                     + 0.3 * sampleBg(lightP + vec2(-step, 0.5 * step));
      float luminance = dot(faceLight, luma);
      float broadLight = smoothstep(0.30, 0.92, luminance);
      float localLight = smoothstep(0.03, 0.45, luminance - uEnvLum);
      float faceHighlight = smoothstep(0.55, 1.0, depth) * broadLight * (0.035 + 0.14 * localLight);
      faceHighlight = faceHighlight * frostedLight / (1.0 + 1.2 * faceHighlight);
      vec3 lightTint = faceLight / max(0.15, max(faceLight.r, max(faceLight.g, faceLight.b)));
      col += (1.0 - col) * mix(vec3(1.0), lightTint, 0.48) * faceHighlight;
    }

    if (depth < 1.0) {
      vec2 tangent = vec2(-outward.y, outward.x);
      vec2 reflectedP = p + outward * shoulderWidth * 0.65 * pxToPanel;
      vec2 spread = tangent * shoulderWidth * 0.30 * pxToPanel;
      vec3 reflected = 0.5 * (sampleBg(reflectedP - spread) + sampleBg(reflectedP + spread));
      col = mix(reflected, col, transmissionWeight);
      vec3 wallNormal = normalize(vec3(outward * sectionNormal.x, sectionNormal.y) + vec3(0.0, 0.0, 1e-6));
      float wallSlope = sectionNormal.x * length(outward);
      float fresnel = 0.043 + 0.957 * pow(clamp(1.0 - wallNormal.z, 0.0, 1.0), 5.0);

      // Project the reflected view direction onto the captured desktop,
      // which serves as a 2D approximation of the surrounding light.
      vec3 reflectionRay = reflect(vec3(0.0, 0.0, -1.0), wallNormal);
      vec2 lightP = reflectedP + reflectionRay.xy * (0.70 * shoulderWidth * pxToPanel);
      vec2 lightSpread = spread * 2.45;
      vec3 environment = 0.25 * (reflected + sampleBg(lightP - lightSpread) + sampleBg(lightP + lightSpread) + sampleBg(lightP));
      float environmentLum = dot(environment, luma);
      float localLight = smoothstep(0.12, 0.89, environmentLum);
      float ambientLight = smoothstep(0.10, 0.90, uEnvLum);
      float localPeak = smoothstep(0.025, 0.46, environmentLum - uEnvLum);

      float linePx = insidePx / dpr;
      float contact = smoothstep(0.05, 1.0, linePx) * (1.0 - smoothstep(1.25, 3.0, linePx));
      float darkBand = smoothstep(0.8, 2.6, linePx) * (1.0 - smoothstep(0.17, 0.42, depth));
      float wallShade = wallSlope * smoothstep(0.12, 0.34, depth) * (0.045 + 0.11 * (1.0 - localLight));
      col *= 1.0 - wallShade - darkBand * (0.045 + 0.09 * brightBackdrop);

      float rimLight = contact * (0.055 + 0.075 * ambientLight + 0.15 * localLight + 0.20 * localPeak);
      float curvedLight = wallSlope * smoothstep(0.035, 0.20, depth)
                        * (0.035 * ambientLight + 0.16 * localLight + 0.43 * localPeak);
      float reflection = rimLight + curvedLight + 0.13 * (fresnel - 0.043);
      reflection = reflection * frostedLight / (1.0 + 0.75 * reflection);
      // Use the light chroma while retaining a neutral grazing reflection.
      vec3 lightTint = environment / max(0.16, max(environment.r, max(environment.g, environment.b)));
      vec3 highlight = mix(vec3(1.0), lightTint, 0.72 * localLight);
      col += (1.0 - col) * highlight * min(0.65, reflection);
    }
  } else {
    col = mix(acrylicSample(p, grain), uBody, 0.09);
  }
  if (strength > 0.001 && uMaterialMix < 1.0) {
    col = mix(mix(acrylicSample(p, grain), uBody, 0.09), col, uMaterialMix);
  }
  // ---------------------------------------------------------------- the cards
  //
  // A card is the same acrylic sample at a lighter blur and a lower density, so it reads as
  // a raised surface rather than as a hole punched in the panel. Drawing them here rather
  // than leaving them to CSS is what lets the two levels share one material: a translucent
  // CSS card over the panel would show the panel's own blur through itself, and the card's
  // edge would read as a second, wider soft band on top of its own radius.
  //
  // PERFORMANCE, and why this is shaped the way it is. At 60fps the panel is 516x1457 device
  // px = 752k fragments, and every extra textureLod in this loop is paid by all of them --
  // even though a card covers a fraction of the panel. The loop used to call acrylicSample()
  // per card, which is a texture fetch (up to 7 of them for 6 cards) plus the saturation and
  // density maths, and the result was discarded for every fragment outside that card.
  //
  // So the per-card sampling is hoisted behind the earliest possible reject: the SDF test
  // happens first, and only a fragment that is actually inside a card pays for the fetch. The
  // card's own sample is then cheaper than the slab's, because a lighter blur is a lower LOD,
  // which is the cheapest kind of texture fetch there is.
  if (uCardsEnabled > 0.5) {
    // One SDF per card, then the fetch. Ordering the loop so the common case (outside every
    // card) touches nothing but arithmetic is the whole optimisation.
    for (int i = 0; i < MAX_CARDS; i++) {
      if (i >= uCardCount) break;
      vec4 card = uCards[i];
      vec2 rel = p - card.xy;

      // THE DRAWER REVEAL, APPLIED PER FRAGMENT.
      //
      // The CSS body uncovers with clip-path: inset(0 0 100% 0) -> inset(0), the same easing and
      // duration as the window height, in BOTH directions -- collapse is expand backwards. The
      // card layer needs the same, and it has to be PER FRAGMENT: cutting a card out whole (a
      // per-card "skip if the card's bottom edge is below the reveal line") made each card pop
      // out in one piece the instant the line crossed its edge -- at the end of a collapse the
      // last card vanished in a single flash instead of being drawn in.
      //
      // uReveal is the drawer's leading edge in p-space. A fragment is KEPT when p.y >= uReveal
      // -- ABOVE the edge -- so on an expand the edge travels DOWN from the panel top and cards
      // appear top-first (matching the DOM text above them); on a collapse it travels back UP
      // and cards are covered bottom-first, the exact reverse. The 0.06 soft band mirrors the
      // CSS mask's soft leading edge.
      float revealCut = smoothstep(uReveal - 0.06, uReveal, p.y);

      // The card's own rounded rect. Same silhouette function as the panel -- one corner
      // language for the whole surface, see the note in the DWM branch above.
      float cr = min(uCardRadiusPx * uDevicePixelRatio / uResolution.y, min(card.z, card.w));
      float csdf = cardDistance(rel, card.zw, cr);
      if (csdf > 0.0) continue;

      // Inside a card from here, and only from here.
      // pLens, not p: a card is part of the same glass, so it displaces with the panel's lens
      // rather than showing undisplaced backdrop through itself. A card sampled at p inside a
      // displaced slab would show a second, unrefracted copy of the background -- the one artefact
      // that would give the layering away.
      // CARDS GET THEIR OWN BLUR, BECAUSE THEY CANNOT BORROW THE PANEL'S.
      //
      vec3 ccol = acrylicSampleCard(p, grain);
      ccol = mix(ccol, uBody, cardDensityF());
      // A REAL-LIT EDGE, not a uniform hairline.
      //
      // The old stroke added a flat 0.06 white all the way around, so every side of every card
      // glowed identically -- no direction, no depth, just a sticker outline.
      //
      // AN OVERHEAD LIGHT, LIKE A CEILING LAMP STRIKING THE TOP BEVEL.
      //
      //   N   the card's 2D surface normal from the SDF gradient -- points OUT of the card
      //       (up on the top edge, sideways on the sides, down on the bottom edge)
      //   L   the light direction: straight DOWN from above in p-space terms means the vector
      //       FROM the surface TO the light points UP (+y), tilted slightly left and toward the
      //       viewer -- one key light, the same "ceiling" every card in the panel answers to.
      //
      // ndl then does all the work with no special cases: the top edge catches a bright wash,
      // the sides fall off by cosine (the left a touch brighter than the right, from the tilt),
      // and the bottom edge tips past zero into a faint contact shadow -- which is what gives
      // the card visible THICKNESS instead of a sticker outline.
      //
      // (The previous Ldir had a negative y -- the highlight landed on the BOTTOM edge, which is
      // why the border never read as lit from above.)
      float caa2 = 1.2 / uResolution.y;
      // Follow the same corner curve for the highlight and the card mask.
      vec2 dx = vec2(caa2, 0.0);
      vec2 dy = vec2(0.0, caa2);
      vec2 gradient = vec2(
        cardDistance(rel + dx, card.zw, cr) - cardDistance(rel - dx, card.zw, cr),
        cardDistance(rel + dy, card.zw, cr) - cardDistance(rel - dy, card.zw, cr)
      );
      vec2 edgeN = gradient / max(length(gradient), 1e-6);
      vec3 Ldir = normalize(vec3(-0.22, 0.94, 0.26));    // key light: overhead, a hair left, slightly forward
      float ndl = dot(vec3(edgeN, 0.0), Ldir);           // ~+1 top edge, ~0 sides, ~-1 bottom edge
      float edgeWidth = mix(2.5, 3.2, uMaterialMix);
      float litEdge = smoothstep(0.0, edgeWidth / uResolution.y, -csdf);
      float rim = (1.0 - litEdge);                       // 1 exactly at the border, fading inward
      float cardLight = (0.085 + 0.135 * max(ndl, 0.0)) * mix(1.0, frostedLight * 0.87, uMaterialMix);
      ccol += vec3(1.0, 0.99, 0.96) * rim * cardLight;
      ccol -= vec3(0.018) * rim * max(-ndl, 0.0);

      float caa = 1.2 / uResolution.y;
      float cover = clamp(-csdf / caa, 0.0, 1.0) * revealCut;
      col = mix(col, ccol, cover);
    }
  }

  // A soft inner edge: a completely flat fill reads as a sticker, and a lit edge is what
  // makes it read as a surface. Symmetric and cheap -- the real material's light direction
  // depends on the window's position on screen, which this shader does not know.
  float inner = 1.0 - smoothstep(0.0, 1.2 / uResolution.y, -sdf);
  col += vec3(0.55, 0.62, 0.75) * inner * 0.05;

  // --------------------------------------------------------------- specular rim
  //
  // The crisp 1px lit edge belongs to the SAME silhouette as the body, so it is drawn from
  // the same sdf. It used to be a CSS box-shadow on .edge, inheriting a border-radius -- a
  // circular rounded rect. Once the body became a superellipse the two disagreed by up to
  // 8px along the diagonal: the bright edge crossed the corner instead of tracing it, and
  // the panel read as a squircle with a circle drawn over it.
  //
  // One CSS pixel, because the CSS rim it replaces was one CSS pixel at any dpr. The band is
  // centred one pixel INSIDE the edge, not on it: the boundary fragment carries only partial
  // alpha (that is what antialiasing is), so a rim drawn exactly on sdf==0 gets multiplied by
  // ~0.4 and reads as a dim smear instead of a lit edge. Pushing it inward by half a pixel
  // puts it on an opaque fragment, which is where the box-shadow used to land.
  //
  // The band is 2 CSS px wide so that at least one pixel CENTRE always lands inside it. A
  // 1px-wide band is narrower than the distance between fragment centres, so it fell between
  // two samples and the rim rendered at a quarter of its intended strength (measured: an
  // 8% lift where 34% was asked for) -- present, but too faint to read as an edge.
  float rimPx = uDevicePixelRatio / uResolution.y;
  float rimDepth = -sdf - rimPx * 0.5;           // 0 half a pixel inside the silhouette
  float rim = 1.0 - smoothstep(rimPx * 0.5, rimPx * 1.5, abs(rimDepth));
  // Top edge catches the light, the sides a little, the bottom almost none -- the same
  // asymmetry the four CSS insets encoded, now expressible as one gradient.
  float rimGain = (1.0 - uMaterialMix) * mix(0.07, 0.34, smoothstep(0.25, 0.95, uv.y));
  col = mix(col, vec3(1.0), rim * rimGain);

  // Alpha: opaque through the body, fading only across the last pixel or so of the
  // silhouette so the rounded edge is antialiased. Written as an explicit clamp rather than
  // smoothstep(0.0, negative, sdf), which is undefined and produced a hard seam.
  float aaw = 1.2 / uResolution.y;
  outColor = vec4(col, clamp(-sdf / aaw, 0.0, 1.0));
}
