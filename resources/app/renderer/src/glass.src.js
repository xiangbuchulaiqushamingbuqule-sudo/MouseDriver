export function createGlass(canvas) {
  const gl = canvas.getContext("webgl2", {
    alpha: true,
    premultipliedAlpha: false,
    antialias: false,
    depth: false,
    stencil: false,
    // NOT 'low-power': that asks the driver for a low-power path, which on a desktop GPU
    // means a slower one for no benefit here.
    powerPreference: "default",
    // NOT preserveDrawingBuffer. It forces the driver to keep a copy of the framebuffer after
    // every frame, which disables a whole class of optimisations and makes every frame
    // markedly slower. It was added so capturePage() could read the frame back, but
    // capturePage() reads the COMPOSITED surface, not the WebGL buffer, so it was never
    // needed. Verified after removing it: screenshots still work.
    preserveDrawingBuffer: false
  });
  if (!gl) return null;
  const compile = (type, src) => {
    const s = gl.createShader(type);
    gl.shaderSource(s, src);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
      const info = gl.getShaderInfoLog(s);
      // Print the offending source lines too: a bare GLSL error string names a line number that
      // is meaningless without them, and this failure mode otherwise costs a rebuild per guess.
      const bad = src.split("\n").slice(0, 400);
      console.error("shader compile failed:", info, "\n--- first lines ---\n" + bad.slice(0, 3).join("\n"));
      throw new Error(`shader: ${info}`);
    }
    return s;
  };
  const prog = gl.createProgram();
  gl.attachShader(prog, compile(gl.VERTEX_SHADER, VERT));
  gl.attachShader(prog, compile(gl.FRAGMENT_SHADER, FRAG));
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
    throw new Error(`link: ${gl.getProgramInfoLog(prog)}`);
  }

  gl.useProgram(prog);
  const vao = gl.createVertexArray();
  gl.bindVertexArray(vao);
  const buf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  const loc = gl.getAttribLocation(prog, "aPos");
  gl.enableVertexAttribArray(loc);
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);

  // Full-resolution sigma in source texels. Keep the saved slider's 0..8 range.
  const GAUSS_R = 280;
  const blurSigmaPx = (value) => 90 * value / 8;
  const liquidSigma = 0.55;  // source texels, light enough to keep the refracted detail
  const liquidCardSigma = 1.30;  // Same blur radius in full-resolution texels.
  const GAUSS_VERT = `#version 300 es
in vec2 aPos;
out vec2 vUv;
void main() { vUv = aPos * 0.5 + 0.5; gl_Position = vec4(aPos, 0.0, 1.0); }`;
  const GAUSS_FRAG = `#version 300 es
precision highp float;
uniform sampler2D uSrc;
uniform vec2 uStep;
uniform float uRadius;
uniform float uSigma;
in vec2 vUv;
out vec4 outColor;
const int R = ${GAUSS_R};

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
}`;
  const gaussProg = gl.createProgram();
  gl.attachShader(gaussProg, compile(gl.VERTEX_SHADER, GAUSS_VERT));
  gl.attachShader(gaussProg, compile(gl.FRAGMENT_SHADER, GAUSS_FRAG));
  gl.linkProgram(gaussProg);
  if (!gl.getProgramParameter(gaussProg, gl.LINK_STATUS)) {
    throw new Error(`gauss link: ${gl.getProgramInfoLog(gaussProg)}`);
  }
  const gaussU = {
    src: gl.getUniformLocation(gaussProg, "uSrc"),
    step: gl.getUniformLocation(gaussProg, "uStep"),
    radius: gl.getUniformLocation(gaussProg, "uRadius"),
    sigma: gl.getUniformLocation(gaussProg, "uSigma"),
  };
  function createGaussianTargets() {
    const textures = [gl.createTexture(), gl.createTexture()];
    const framebuffers = [gl.createFramebuffer(), gl.createFramebuffer()];
    for (let i = 0; i < textures.length; i++) {
      gl.bindTexture(gl.TEXTURE_2D, textures[i]);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffers[i]);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, textures[i], 0);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    return { textures, framebuffers, width: 0, height: 0 };
  }
  const backdropGaussian = createGaussianTargets();
  const liquidGaussian = createGaussianTargets();
  const cardGaussian = createGaussianTargets();
  const gaussVao = gl.createVertexArray();
  gl.bindVertexArray(gaussVao);
  const gaussBuf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, gaussBuf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  const gaussLoc = gl.getAttribLocation(gaussProg, "aPos");
  gl.enableVertexAttribArray(gaussLoc);
  gl.vertexAttribPointer(gaussLoc, 2, gl.FLOAT, false, 0, 0);

  const runGaussian = (srcTex, width, height, sigma, targets = backdropGaussian) => {
    const { textures, framebuffers } = targets;
    if (width !== targets.width || height !== targets.height) {
      targets.width = width;
      targets.height = height;
      for (const target of textures) {
        gl.bindTexture(gl.TEXTURE_2D, target);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
      }
    }
    gl.useProgram(gaussProg);
    gl.bindVertexArray(gaussVao);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(gaussU.src, 0);
    gl.viewport(0, 0, width, height);
    gl.disable(gl.BLEND);

    gl.uniform1f(gaussU.sigma, Math.max(0.02, sigma));
    gl.uniform1f(gaussU.radius, 3 * sigma);
    gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffers[1]);
    gl.bindTexture(gl.TEXTURE_2D, srcTex);
    gl.uniform2f(gaussU.step, 1 / width, 0);
    gl.drawArrays(gl.TRIANGLES, 0, 3);

    gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffers[0]);
    gl.bindTexture(gl.TEXTURE_2D, textures[1]);
    gl.uniform2f(gaussU.step, 0, 1 / height);
    gl.drawArrays(gl.TRIANGLES, 0, 3);

    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, w, h2);
    gl.bindTexture(gl.TEXTURE_2D, textures[0]);
    gl.useProgram(prog);
    gl.bindVertexArray(vao);
    return textures[0];
  };

  const U = {};
  for (const name of [
    "uResolution",
    "uAspect",
    "uRadiusPx",
    "uSquircle",
    "uRefract",
    "uMaterialMix",
    "uBgNormal",
    "uZRadius",
    "uEnvLum",
    "uLodBias",
    "uDwmBackdrop",
    "uSaturation",
    "uNoise",
    "uDensity",
    "uBody",
    "uBlurTaps",
    "uCards",
    "uCardCount",
    "uCardRadiusPx",
    "uDevicePixelRatio",
    "uCardsEnabled",
  "uReveal",
    "uBg",
    "uBgCard",
    "uBgScale",
    "uBgOffset",
    "uBgValid"
  ]) {
    U[name] = gl.getUniformLocation(prog, name);
  }
  const tex = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  // LINEAR, NOT LINEAR_MIPMAP_LINEAR.
  //
  // tex is now only a staging target: the capture is uploaded into it and immediately read by
  // the Gaussian's downsample pass, which is a plain texture() fetch. No mip chain is ever built,
  // and a MIN_FILTER that requires one makes the texture INCOMPLETE -- sampling an incomplete
  // texture returns black in WebGL, which is why the backdrop came out solid black while every
  // size and mapping value looked correct.
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([18, 20, 27, 255]));
  const state = {
    radiusPx: 30,
    /// Apple-style continuous corners. On by default: 液态玻璃 is the first option in the switch,
    /// and 普通效果 is the same surface with the refraction layer off -- not a different shape.
    squircle: true,
    /// The 液态玻璃 refraction layer's maximum displacement, in p-units. 0 = off, which is what
    /// 普通效果 uses: the lens is the ONLY difference between the two looks, so at 0 the two are
    /// identical by construction. ~0.006 is about 4 CSS px at this panel's height.
    refract: 0,
    // How much of the panel's own body colour sits over the blurred backdrop. The legibility
    // knob: higher is darker and more readable, lower is more see-through.
    //
    // 0.42 leaves the blurred desktop clearly visible as colour and shape while the panel's
    // own text still reads on top of it. The 浓度 slider in the 外观 section covers 0..0.85.
    acrylicTint: 0.42,
    // Blur, as a mipmap LOD. The capture is the whole display (2560px wide here, so ~11
    // levels). LOD 4 is a 16x downsample: text behind the panel becomes unreadable shapes
    // while the desktop's layout still shows through, which is what the Windows material
    // looks like. Higher starts to look like flat colour rather than a blurred desktop.
    acrylicBlur: 4,
    // Saturation lift. Blurring averages colours toward grey; the real material is vivid, and
    // without this the panel reads as frosted plastic. 1.45 is about where a dark desktop
    // still shows its colour through the tint.
    //
    // FIXED, not a slider. Pushing this much past 1.5 makes the panel read as a colour filter
    // over the desktop rather than as a surface, so there is no useful range to hand over.
    acrylicSaturation: 1.45,
    // Grain amplitude, in 0..1 of the colour range. Deliberately tiny: it exists to break up
    // the banding that a flat tint over a blurred gradient produces on a dark desktop, and
    // anything visible as texture is a bug.
    //
    // FIXED, not a slider, for the same reason: the only values that look right are the ones
    // in a very narrow band around this, and everything outside it is visibly wrong.
    acrylicNoise: 0.012,
    // The body colour the density mixes toward. Neutral dark, so a blurred colourful desktop
    // keeps its hue instead of turning blue-grey.
    acrylicBody: [0.09, 0.095, 0.11],
    // Desktop luminance, written from the backdrop capture. 0.5 is a neutral default so the
    // first frame (before any capture lands) looks the same as before.
    envLum: 0.5,
    // ---------------------------------------------------------- nested surfaces
    //
    // The cards are drawn by this shader rather than left as a CSS fill. Each entry is
    // [centreX, centreY, halfWidth, halfHeight] in p-space, y-up, relative to the panel.
    // Empty by default; app.js measures the real cards and fills this in.
    cards: [],
    // 14: the original value, restored. Converted to p-units in the card loop by dividing by
    // uResolution.y (device px), which is why uDevicePixelRatio has to come along. Capped by
    // the card's own height so a short card keeps a proportionate radius.
    cardRadiusPx: 14,
    // The ratio resize() was last called with. Needed so the shader can convert CSS px
    // into device px; see uDevicePixelRatio.
    devicePixelRatio: 1,
    // 0 disables the whole nested path, which is the fallback when the cards cannot be
    // measured (collapsed panel, or a layout that has not settled yet).
    cardsEnabled: 0,
    rawSample: 0,
    bgValid: 0,
    bgScale: [1, 1],
    bgOffset: [0, 0],
    /** The texture render() binds as uBg: the Gaussian result once a frame has arrived, else
     *  the raw upload target. Set by setBackgroundPng; see runGaussian. */
    bgTex: null,
    /** Half-resolution Gaussian for the liquid cards, refreshed with the backdrop. */
    bgCardTex: null,
    bgW: 0,
    bgH: 0,
    /** Size of the SOURCE capture (before the quarter-size downsample). Only used for reporting. */
    bgSrcW: 0,
    bgSrcH: 0,
    /**
     * Added to the blur LOD so a half-resolution stream blurs by the same amount as a
     * full-resolution one. See setSourceScale.
     */
    bgLodBias: 0,
    /**
     * 1 when Windows draws the blur, so this shader must not sample the desktop at all.
     *
     * Set from the renderer once main has confirmed the system backdrop material was accepted;
     * left 0 it keeps the original capture-based path, which is also what happens on a Windows
     * build too old for DWMWA_SYSTEMBACKDROP_TYPE.
     */
    dwmBackdrop: 0
  };
  let w = 1;
  let h2 = 1;
  let materialFrame = null;
  let normalTexture = null;
  function updateBackdropBlur() {
    const width = state.bgSrcW;
    const height = state.bgSrcH;
    const liquid = state.refract > 0.001 || !!materialFrame;
    const normalSigma = blurSigmaPx(materialFrame?.blur ?? state.acrylicBlur);
    state.bgW = width;
    state.bgH = height;
    normalTexture = (!liquid || materialFrame) && normalSigma > 0
      ? runGaussian(tex, width, height, normalSigma) : tex;
    state.bgTex = liquid ? runGaussian(tex, width, height, liquidSigma, liquidGaussian) : normalTexture;
    state.bgCardTex = liquid && state.cardsEnabled
      ? runGaussian(tex, width, height, liquidCardSigma, cardGaussian)
      : null;
  }

  return {
    gl,
    state,
    setMaterialFrame(frame) {
      if (!frame && materialFrame && state.refract <= 0.001 &&
          materialFrame.blur === state.acrylicBlur) {
        materialFrame = null;
        state.bgTex = normalTexture || tex;
        state.bgCardTex = null;
        return;
      }
      if (!frame && materialFrame && state.refract > 0.001 && state.bgCardTex) {
        materialFrame = null;
        normalTexture = tex;
        return;
      }
      const refresh = !frame || !materialFrame || frame.blur !== materialFrame.blur;
      materialFrame = frame;
      if (refresh && state.bgSrcW && state.bgSrcH) updateBackdropBlur();
    },
    resize(cssW, cssH, dpr) {
      // THE BUFFER ALWAYS MATCHES THE WINDOW. Do not "optimise" this.
      //
      // A version that only ever GREW the allocation, to avoid discarding the drawing buffer
      // during a height animation, broke the panel outright: the buffer stayed at the expanded
      // size while the window shrank, and because the canvas is width:100%; height:100% the
      // browser stretched the tall buffer down into the short window. The result was a visibly
      // squashed, distorted panel. The shader's uResolution has to describe the buffer it is
      // drawing into, and the buffer has to describe the box it is shown in; keeping those three
      // in agreement matters more than avoiding a reallocation.
      w = Math.max(1, Math.round(cssW * dpr));
      h2 = Math.max(1, Math.round(cssH * dpr));
      if (canvas.width !== w || canvas.height !== h2) {
        canvas.width = w;
        canvas.height = h2;
      }
      // THE ELEMENT'S CSS SIZE IS PINNED TO THE BUFFER, EVERY TIME.
      //
      // The canvas must be shown at exactly the resolution it was drawn at. width:100% in the
      // stylesheet cannot guarantee that: during a height animation the buffer lags the window by
      // a frame, and a 851px buffer displayed in an 804px box is a 6% vertical squash -- the
      // material visibly distorts, which reads as the glass turning into the plain look for the
      // duration of the collapse. Measured on consecutive frames: buffer 937/916/851/255 against
      // window 933/892/804/221.
      //
      // Writing the device-pixel size back as CSS px at the current dpr makes the two agree by
      // construction: the buffer is what the shader drew into, and the element is shown at that
      // size. A stale buffer then shows a slightly wrong EXTENT for one frame instead of a
      // distorted image -- and the window clips the overhang.
      canvas.style.width = cssW + "px";
      canvas.style.height = cssH + "px";
      gl.viewport(0, 0, w, h2);
      state.devicePixelRatio = dpr;
    },
    // Upload the helper’s bottom-up RGBA frame.
    setBackgroundRaw(bytes, width, height) {
      if (!Number.isInteger(width) || !Number.isInteger(height) || width < 1 || height < 1 ||
          bytes.byteLength !== width * height * 4) return null;
      gl.bindTexture(gl.TEXTURE_2D, tex);
      // The helper has already converted BGRX to bottom-up RGBA.
      if (state.bgSrcW === width && state.bgSrcH === height) {
        gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, bytes);
      } else {
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, bytes);
      }
      state.bgSrcW = width;
      state.bgSrcH = height;
      updateBackdropBlur();
      state.bgValid = 1;
      // Estimate the same ambient color without an ImageBitmap or a canvas
      // round trip. The grid covers the whole image, independent of Y order.
      let r = 0, g = 0, b = 0;
      const n = 32;
      for (let y = 0; y < n; y++) {
        const row = Math.min(height - 1, Math.floor((y + 0.5) * height / n));
        for (let x = 0; x < n; x++) {
          const col = Math.min(width - 1, Math.floor((x + 0.5) * width / n));
          const i = (row * width + col) * 4;
          r += bytes[i]; g += bytes[i + 1]; b += bytes[i + 2];
        }
      }
      r /= n * n; g /= n * n; b /= n * n;
      const env = {r: Math.round(r), g: Math.round(g), b: Math.round(b),
        lum: +((0.2126 * r + 0.7152 * g + 0.0722 * b) / 255).toFixed(3)};
      return {width: state.bgW, height: state.bgH, env, shrink: 1};
    },
    async setBackgroundPng(bytes) {
      // image/jpeg: the helper sends JPEG again (see the note on the encoder in Program.cs --
      // PNG was lossless but capped the stream at 30fps, which made dragging stutter).
      const blob = new Blob([bytes], { type: "image/jpeg" });
      const bitmap = await createImageBitmap(blob, { imageOrientation: "flipY" });
      const bw = bitmap.width;
      const bh = bitmap.height;
      let source = bitmap;
      let sw = bw;
      let sh = bh;
      let shrink = 1;
      try {
        if (bw > 4096) {
          shrink = 2;
          sw = Math.max(1, Math.round(bw / shrink));
          sh = Math.max(1, Math.round(bh / shrink));
          if (!this._bgCanvas) this._bgCanvas = document.createElement("canvas");
          const cv = this._bgCanvas;
          if (cv.width !== sw || cv.height !== sh) {
            cv.width = sw;
            cv.height = sh;
            this._bgCtx = cv.getContext("2d", { alpha: false });
          }
          const ctx = this._bgCtx || (this._bgCtx = cv.getContext("2d", { alpha: false }));
          if (ctx) {
            ctx.drawImage(bitmap, 0, 0, sw, sh);
            source = cv;
          } else {
            shrink = 1;
            sw = bw;
            sh = bh;
          }
        }
      } catch {
        shrink = 1;
        sw = bw;
        sh = bh;
        source = bitmap;
      }
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, source);
      const env = envFromBitmap(bitmap);
      bitmap.close?.();
      state.bgSrcW = sw;
      state.bgSrcH = sh;
      updateBackdropBlur();
      state.bgValid = 1;
      return { width: state.bgW, height: state.bgH, env, shrink };
    },
    /**
     * Shift the sampled mip level so a smaller backdrop blurs like a full-size one.
     *
     * THE SIGN IS NEGATIVE. This has been wrong in both directions now, so here is the
     * derivation it has to satisfy, not an assertion:
     *
     *   A level-L texel covers 2^L x 2^L texels of level 0, so its UV footprint is 2^L / W.
     *   The shader maps UV across the whole display, so the blur seen on screen is
     *   (2^L / W) * displayWidth. Equal visual blur across two textures of widths W1 and W2
     *   therefore needs
     *       2^L1 / W1 = 2^L2 / W2   =>   L1 - L2 = log2(W1 / W2)
     *   and with a 2560 display and a 1280 stream, L2 = L1 - 1.
     *
     * So halving the source resolution makes the same blur land one level LOWER, and the bias
     * is -log2(displayWidth / streamWidth). The inverted sign was tried and is wrong: it
     * pushed lod + bias negative for every small blur setting, where the max(..., 0.0) in
     * sampleBg clamped it to level 0 -- the raw, unfrosted desktop.
     */
    setSourceScale(displayWidth, streamWidth) {
      state.bgLodBias = streamWidth > 0 && displayWidth > 0 ? -Math.log2(displayWidth / streamWidth) : 0;
    },
    /**
     * Set the p-space -> uv mapping.
     *
     * Separate from setBackground because it changes whenever the window moves or resizes,
     * while the texture does not -- the texture is the whole display, so it survives both.
     * Keeping them apart is what removed the re-capture-per-resize that made the panel
     * stutter.
     */
    setMapping(scale, offset) {
      state.bgScale = scale;
      state.bgOffset = offset;
    },
    /**
     * Change the blur amount without waiting for the next capture.
     *
     * The Gaussian radius is baked into the texture by runGaussian, so a slider move has to
     * re-run the passes over the last uploaded frame. Re-uploading from the JPEG is not an option
     * (the encoded bytes are gone), so the SOURCE texture is kept -- tex still holds the last
     * upload -- and the blur is simply recomputed from it. That is two small draw calls at quarter
     * resolution, fast enough to run on every pointer event of a slider drag.
     *
     * srcW/srcH are needed because runGaussian sizes its targets from the source dimensions, and
     * state.bgW/bgH describe the BLURRED result, not the source.
     */
    /**
     * Test-only: read a thin horizontal strip out of the backdrop texture.
     *
     * The alignment measurement needs to know WHEN the pixels behind the panel actually changed,
     * not when the renderer believes they did. Everything else in this file reports intent --
     * timestamps, sequences, "frame applied" -- and every one of those was wrong at some point.
     * A pixel readback cannot be wrong: it is the texture the shader is about to sample.
     *
     * Reads one row (so the cost is a few hundred bytes, not a full frame) at y in texture
     * space, returning the raw RGBA row.
     */
    readBgRow(y) {
      if (!state.bgTex || !state.bgW || !state.bgH) return null;
      const yy = Math.max(0, Math.min(state.bgH - 1, Math.round(y)));
      const w = state.bgW;
      const buf = new Uint8Array(w * 4);
      // Bind the texture to a throwaway FBO so readPixels can be called on it -- WebGL2 cannot
      // read a texture that is not attached to the current framebuffer.
      if (!this._probeFbo) this._probeFbo = gl.createFramebuffer();
      gl.bindFramebuffer(gl.FRAMEBUFFER, this._probeFbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, state.bgTex, 0);
      const ok = gl.checkFramebufferStatus(gl.FRAMEBUFFER) === gl.FRAMEBUFFER_COMPLETE;
      let out = null;
      if (ok) {
        gl.readPixels(0, yy, w, 1, gl.RGBA, gl.UNSIGNED_BYTE, buf);
        let err = gl.getError();
        if (err === gl.NO_ERROR) out = Array.from(buf);
        else out = { error: err };
      }
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      return out;
    },
    setBlur(value) {
      state.acrylicBlur = Math.max(0, Math.min(8, Number(value) || 0));
      if (!state.bgSrcW || !state.bgSrcH) return;
      updateBackdropBlur();
    },
    /**
     * Set the nested surfaces (the cards), as a list of
     * [centreX, centreY, halfWidth, halfHeight] in p-space.
     *
     * Passing an empty list, or enabled=false, leaves the cards to the CSS fallback. The
     * count is capped at the shader's MAX_CARDS, and the array is padded so the uniform call
     * always has a fixed size.
     */
    setCards(list, enabled) {
      state.cards = (list || []).slice(0, 6).map((c) => [c[0], c[1], c[2], c[3]]);
      const wasEnabled = state.cardsEnabled;
      state.cardsEnabled = enabled && state.cards.length ? 1 : 0;
      if (!state.cardsEnabled) state.bgCardTex = null;
      if (!wasEnabled && state.cardsEnabled && state.bgSrcW && state.bgSrcH &&
          (state.refract > 0.001 || materialFrame)) {
        state.bgCardTex = runGaussian(tex, state.bgSrcW, state.bgSrcH, liquidCardSigma, cardGaussian);
      }
    },
    /** Whether the shader is currently drawing the cards (as opposed to the CSS fallback).
     *
     *  app.js reads this to drop the CSS card fill while the shader owns the surface. Both
     *  layers drawing the same card is what put a second, wider arc on top of the 14px
     *  radius -- the CSS fill and its 1px border sit at z-index 2, above the canvas at 1. */
    get cardsDrawnByShader() {
      return state.cardsEnabled === 1;
    },
    render(t) {
      gl.useProgram(prog);
      gl.bindVertexArray(vao);
      // state.bgTex is the Gaussian result; tex is only the upload target now. Falling back to
      // tex keeps the very first frames (before any capture) from sampling nothing.
      gl.bindTexture(gl.TEXTURE_2D, state.bgTex || tex);
      // render() is the only place that draws to the canvas, and it does not otherwise set a
      // viewport -- runGaussian restores it, but doing it here too makes the invariant local
      // rather than a promise held by another function.
      gl.viewport(0, 0, w, h2);
      gl.uniform2f(U.uResolution, w, h2);
      gl.uniform1f(U.uAspect, w / h2);
      gl.uniform1f(U.uRadiusPx, state.radiusPx);
      if (U.uSquircle) gl.uniform1f(U.uSquircle, state.squircle ? 1 : 0);
      const liquidMix = materialFrame?.mix ?? (state.refract > 0.001 ? 1 : 0);
      gl.uniform1f(U.uRefract, materialFrame?.refract ?? state.refract);
      gl.uniform1f(U.uMaterialMix, liquidMix);
      if (U.uZRadius) gl.uniform1f(U.uZRadius, 40.0);
      if (U.uEnvLum) gl.uniform1f(U.uEnvLum, state.envLum);
      gl.uniform1f(U.uDwmBackdrop, state.dwmBackdrop ? 1 : 0);
      gl.uniform1f(U.uLodBias, state.bgLodBias);
      gl.uniform1f(U.uSaturation, state.acrylicSaturation);
      gl.uniform1f(U.uNoise, state.acrylicNoise);
      gl.uniform1f(U.uDensity, materialFrame?.tint ?? state.acrylicTint);
      if (U.uBody) gl.uniform3f(U.uBody, ...state.acrylicBody);
      if (U.uBlurTaps) gl.uniform1f(U.uBlurTaps, state.blurTaps ?? 1);
      const flat = new Float32Array(24);
      const n = Math.min(state.cards.length, 6);
      for (let i = 0; i < n; i++) {
        flat[i * 4] = state.cards[i][0];
        flat[i * 4 + 1] = state.cards[i][1];
        flat[i * 4 + 2] = state.cards[i][2];
        flat[i * 4 + 3] = state.cards[i][3];
      }
      if (U.uCards) gl.uniform4fv(U.uCards, flat);
      if (U.uCardCount) gl.uniform1i(U.uCardCount, n);
      if (U.uCardRadiusPx) gl.uniform1f(U.uCardRadiusPx, state.cardRadiusPx);
      if (U.uDevicePixelRatio) gl.uniform1f(U.uDevicePixelRatio, state.devicePixelRatio);
      if (U.uCardsEnabled) gl.uniform1f(U.uCardsEnabled, state.cardsEnabled);
  // THE DRAWER LINE TRACKS THE WINDOW HEIGHT OVER THE CONTENT REGION ONLY.
  //
  // Two constraints fix two symptoms:
  //
  //   1. It must follow innerHeight (not an independent clock): the window height arrives early
  //      on a collapse (COLLAPSE_ARRIVE_AT 0.56), and a clock-driven line kept drawing cards
  //      below a 91px window -- a grey block hanging under the capsule at the end of the
  //      collapse.
  //   2. It must span THE BODY'S OWN BOX, not the whole panel. The p-space maps the full panel
  //      height to [-0.5, +0.5], but the CSS body reveals over ITS element: clip-path
  //      inset(0 0 100% 0) on .body, whose top edge sits below the header and whose height is
  //      bodyHeight. Deriving the line from panel-height fractions instead made the shader and
  //      the CSS disagree on progress -- the text (CSS) revealed faster or slower than the card
  //      layer (shader), which read as "卡片层还没出来字先出来了".
  //
  // Reading the body's live box keeps the two on ONE number: the reveal fraction is
  // (window.innerHeight - bodyTop) / bodyHeight, identical to what the CSS clip implies.
  // THE REVEAL FRACTION COMES FROM THE ANIMATION LOOP (state.revealFrac) WHILE AN ANIMATION IS
  // RUNNING -- the same eased value that drives setHeight, zero lag against the window. AT REST
  // the loop is not running, and a stale last-written value would leave the card layer stuck
  // (a collapse ends at 0 = fully closed); at rest the panel's own state is the truth:
  // expanded -> 1, collapsed -> 0.
  let lin = (panelAnimating !== false && typeof state.revealFrac === 'number')
    ? state.revealFrac
    : (document.body.classList.contains('expanded') ? 1 : 0);
  // MATCH THE TEXT'S CLOCK AND CURVE.
  //
  // The text transition is 0.24s on cubic-bezier(0.16, 1, 0.3, 1) -- a strong ease-out that is
  // ~80% done in the first 100ms. The card layer used to follow the WINDOW's S-curve (slow
  // start), which left it visibly trailing the text no matter how the total duration was
  // compressed: same duration, completely different pace.
  //
  // So the card layer now runs its own clock: linear progress compressed into the first 80% of
  // the window's travel (=> 0.24s total, same as the text), then shaped by an ease-out cubic --
  // the same family as the text's curve, so both start fast and settle together.
  // 0.6 => the cards finish in 0.30 x 0.6 = 0.18s, well before the 0.24s text -- the surface is
  // fully frosted by the time the content settles, and the quartic ease-out (vs cubic) makes the
  // tail end cleanly instead of trailing.
  let frac = Math.min(1, lin / 0.6);
  frac = 1 - Math.pow(1 - frac, 4);
  // THE LINE TRAVELS TOP -> BOTTOM ON AN EXPAND (and bottom -> top on a collapse).
  //
  // uReveal is the position of the drawer's leading edge in p-space: +0.5 is the panel's top,
  // -0.5 its bottom. A fragment is KEPT when p.y >= uReveal (above the edge), so:
  //   expand:  edge starts AT the top (+0.5, nothing visible) and travels DOWN to -0.5 (all
  //            visible) -- cards appear top-first, matching the CSS text above them.
  //   collapse: the edge travels back UP -- cards are covered bottom-first, the reverse.
  // The previous `(-0.5 + frac)` travelled the other way, which made the EXPAND look like a
  // collapse (cards appearing bottom-first while the text appeared top-first).
  // uReveal = the drawer edge: +0.5 at the panel top (nothing kept), -0.5 at the bottom
  // (everything kept). Expand drives it downward; collapse drives it back up.
  if (U.uReveal) gl.uniform1f(U.uReveal, 0.5 - frac);
      gl.uniform2f(U.uBgScale, state.bgScale[0], state.bgScale[1]);
      gl.uniform2f(U.uBgOffset, state.bgOffset[0], state.bgOffset[1]);
      gl.uniform1f(U.uBgValid, state.bgValid);
      gl.uniform1i(U.uBg, 0);
      gl.activeTexture(gl.TEXTURE2);
      gl.bindTexture(gl.TEXTURE_2D, normalTexture || tex);
      gl.uniform1i(U.uBgNormal, 2);
      gl.activeTexture(gl.TEXTURE0);
      if (U.uBgCard) { gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, state.bgCardTex || state.bgTex || tex); gl.uniform1i(U.uBgCard, 1); gl.activeTexture(gl.TEXTURE0); }
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
  };
}

// app.js
var $ = (id) => document.getElementById(id);
var params = new URLSearchParams(location.search);
var ui = {
  dot: $("dot"),
  name: $("name"),
  pct: $("pct"),
  capsule: $("capsule"),
  fill: $("fill"),
  battNote: $("batt-note"),
  nav: $("nav"),
  body: $("body"),
  inner: $("body-inner"),
  close: $("btn-close")
};
document.body.dataset.glass = params.get("glass") || "css";
var OPAQUE = params.get("opaque") === "1";
if (OPAQUE) {
  document.body.classList.add("no-glass");
}
var glassCanvas = $("glass");
var slab = $("slab");
var glass = null;
if (document.body.dataset.glass !== "css") {
  try {
    glass = createGlass(glassCanvas);
    if (!glass) {
      log("WebGL2 \u4E0D\u53EF\u7528\uFF0C\u6750\u8D28\u56DE\u9000\u4E3A\u7EAF\u8272");
      document.body.classList.add("no-glass");
    }
  } catch (err) {
    log(`\u6750\u8D28\u521D\u59CB\u5316\u5931\u8D25: ${err.message}`);
    document.body.classList.add("no-glass");
  }
} else {
  log("\u6750\u8D28\uFF1ACSS \u56DE\u9000\uFF08\u672A\u542F\u7528 shader\uFF09");
  document.body.classList.add("no-glass");
}
var frameStats = { count: 0, total: 0, worst: 0 };
var GLASS_TICK_MS = 50;
var LIGHT_ANIM_MS = 4e3;
var reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
var motionReduced = reduceMotion.matches;
reduceMotion.addEventListener?.("change", (e) => {
  motionReduced = e.matches;
  glassWake();
});
var glassRaf = null;
var glassDirty = true;
// Warm the refresh-rate measurement now, at startup, so main knows the display's real rate before
// the first gesture rather than discovering it on the first pointer move. streamPeriodMs() takes
// a 250ms rAF sample and reports it; calling it here costs one frame of rAF time and makes the
// very first drag run at the correct rate.
requestAnimationFrame(() => streamPeriodMs());
var glassLastTick = 0;
var backdropBusy = false;
var lastBackdropLog = -Infinity;
var backdropRetry = null;
var lastGlassActivity = 0;
var wakeLog = { pointer: 0, resize: 0, move: 0, expand: 0, backdrop: 0, visibility: 0, init: 0 };
var noteErrors = /* @__PURE__ */ new Map();
var live = [];
var expanded = false;
var status = null;
var active = null;
var disconnecting = false;
var connecting = false;
var pollTimer = null;
var polling = false;
var lastLogToFile = 0;
function log(line) {
  const now = performance.now();
  if (now - lastLogToFile > 250) {
    lastLogToFile = now;
    window.mouseApi?.log?.(line);
  }
}
var L10N = {
  connection: { wireless: "\u65E0\u7EBF", wired: "\u6709\u7EBF" },
  detail: { HyperSpeed: "HyperSpeed \u63A5\u6536\u5668", Bluetooth: "\u84DD\u7259", USB: "USB" },
  battery: {
    Charging: "\u5145\u7535\u4E2D",
    Discharging: "\u653E\u7535\u4E2D",
    Full: "\u5DF2\u5145\u6EE1",
    Unknown: ""
  }
};
function zh(table, key2) {
  if (!key2) return "";
  return table[key2] ?? key2;
}
function h(tag, cls, text) {
  const el = document.createElement(tag);
  if (cls) el.className = cls;
  if (text != null) el.textContent = text;
  return el;
}
function withTimeout(promise, ms, label) {
  return Promise.race([
    promise,
    new Promise((_, reject) => setTimeout(() => reject(new Error(`${label} \u8D85\u65F6`)), ms))
  ]);
}
function native(action2, promise) {
  return promise.then(
    (data) => {
      if (data && data.ok === false) throw new Error(data.error || "\u539F\u751F\u901A\u9053\u5931\u8D25");
      return data && data.data !== void 0 ? data.data : data;
    },
    (err) => {
      throw new Error(err && err.message ? err.message : "\u539F\u751F\u901A\u9053\u5931\u8D25");
    }
  );
}
async function tryWebHid() {
  if (!navigator.hid) throw new Error("\u6B64\u73AF\u5883\u4E0D\u652F\u6301 WebHID");
  const filters = SUPPORTED_HID_FILTERS;
  let devices = await navigator.hid.getDevices?.() ?? [];
  if (!devices.length) {
    devices = await navigator.hid.requestDevice({ filters });
  }
  if (!devices.length) throw new Error("\u6CA1\u6709\u5DF2\u6388\u6743\u6216\u5DF2\u9009\u62E9\u7684\u8BBE\u5907");
  let best = null;
  let bestScore = 0;
  for (const d of devices) {
    const score = clientSupportScore(d);
    if (score > bestScore) {
      best = d;
      bestScore = score;
    }
  }
  if (!best) throw new Error("\u6CA1\u6709\u53D7\u652F\u6301\u7684\u8BBE\u5907");
  const client = createSupportedClient(best);
  try {
    await client.open();
  } catch (error) {
    try { await client.close(); } catch {}
    throw error;
  }
  return { kind: "webhid", client, transport: "WebHID", vidpid: vidpidOf(best) };
}
function vidpidOf(device) {
  const v = device.vendorId ?? 0;
  const p = device.productId ?? 0;
  return `${v.toString(16).padStart(4, "0")}:${p.toString(16).padStart(4, "0")}`.toUpperCase();
}
async function tryNative() {
  if (!window.mouseApi?.connect) throw new Error("\u539F\u751F\u901A\u9053\u4E0D\u53EF\u7528");
  const res = await native("connect", window.mouseApi.connect());
  const client = {
    setPollingRate: (hz) => native("setPolling", window.mouseApi.setPolling(hz)),
    setDpi: (dpi2, dpiY) => native("setDpi", window.mouseApi.setDpi(dpi2, dpiY)),
    // The per-stage editor. Without these the stage rows' Apply button and the stage chips were
    // both inert on the native transport -- the UI showed them as available because the underlying
    // driver implements them, but there was no route from the renderer to the device.
    setDpiStageValue: (index, value) => native("setDpiStageValue", window.mouseApi.setDpiStageValue(index, value)),
    setActiveDpiStage: (index) => native("setActiveDpiStage", window.mouseApi.setActiveDpiStage(index))
  };
  return { kind: "native", transport: "node-hid", vidpid: res?.vidpid || "\u2014", client };
}
async function closeMouseConnection(connection) {
  if (!connection) return;
  if (connection.kind === "webhid") await connection.client.close();
  else await native("disconnect", window.mouseApi.disconnect());
}
async function connect() {
  if (active || disconnecting || connecting) return;
  connecting = true;
  try {
  ui.battNote.textContent = "\u8FDE\u63A5\u4E2D\u2026";
  const failures = [];
  for (const [name, attempt] of [["WebHID", tryWebHid], ["node-hid", tryNative]]) {
    let connection = null;
    try {
      active = await attempt();
      connection = active;
      const st = await readStatus() || {};
      if (active !== connection) return;
      paint(st);
      if (expanded) buildBody(st);
      const b = st.brand || "\u2014";
      const n = st.name || "\u2014";
      log(`\u5DF2\u8FDE\u63A5 ${n.startsWith(b) ? n : `${b} ${n}`}\uFF08${name}\uFF09`);
      touch();
      return;
    } catch (err) {
      // The user may have disconnected during the initial status read.
      // Do not fall back to another transport and reconnect behind their back.
      if (connection && active !== connection) return;
      failures.push(`${name}: ${err && err.message ? err.message : err}`);
      active = null;
      try { await closeMouseConnection(connection); } catch {}
    }
  }
  active = null;
  status = null;
  ui.dot.className = "dot";
  ui.name.textContent = "\u672A\u8FDE\u63A5";
  ui.pct.textContent = "\u2014";
  ui.fill.style.width = "0%";
  ui.battNote.textContent = "\u70B9\u4E0B\u65B9\u8FDE\u63A5";
  tip(ui.nav, "\u8FDE\u63A5\u9F20\u6807");
  log(`\u8FDE\u63A5\u5931\u8D25 \u2014\u2014 ${failures.join(" | ")}`);
  } finally {
    connecting = false;
  }
}
async function readStatus() {
  if (!active) throw new Error("\u5C1A\u672A\u8FDE\u63A5");
  return active.kind === "webhid" ? withTimeout(active.client.readStatus(), 12e3, "readStatus") : native("status", window.mouseApi.status());
}
function paint(st) {
  status = st;
  const b = st.brand;
  const n = st.name;
  const full = b && n ? n.startsWith(b) ? n : `${b} ${n}` : b || n || "";
  ui.name.textContent = full || "\u5DF2\u8FDE\u63A5";
  ui.dot.className = "dot on";
  const pct = st.batteryPercent;
  if (pct == null) {
    ui.pct.textContent = "\u2014";
    updateBatteryIndicator("");
    ui.fill.style.width = "0%";
    ui.battNote.textContent = "\u65E0\u7535\u91CF\u6570\u636E";
    return;
  }
  ui.pct.textContent = `${pct}%`;
  updateBatteryIndicator(st.batteryState);
  ui.fill.style.width = `${pct}%`;
  ui.fill.style.setProperty("--battery-level", `${pct}%`);
  ui.battNote.textContent = "";
}
function pollInterval() {
  // Device telemetry has its own cadence, independent of the glass renderer.
  return active ? 1000 : 0;
}
async function pollOnce() {
  if (polling || !active) return;
  const connection = active;
  polling = true;
  try {
    const st = await readStatus();
    if (active !== connection) return;
    paint(st);
    applyLive(st);
    window.__polls = (window.__polls || 0) + 1;
    window.__lastPoll = Date.now();
  } catch (err) {
    window.__pollErrors = (window.__pollErrors || 0) + 1;
    window.__lastPollError = err && err.message;
  } finally {
    polling = false;
  }
}
function schedulePoll() {
  if (pollTimer) clearTimeout(pollTimer);
  pollTimer = null;
  const ms = pollInterval();
  if (!ms) return;
  pollTimer = setTimeout(async () => {
    await pollOnce();
    schedulePoll();
  }, ms);
}
function applyLive(st) {
  for (const fn of live) fn(st);
}
function touch() {
  pollOnce();
  schedulePoll();
}
slab.addEventListener("pointerenter", () => {
  wakeLog.pointer += 1;
  glassTouch();
});
slab.addEventListener("pointermove", () => {
  glassTouch();
});
slab.addEventListener("pointerleave", () => {
  glassWake();
});
new ResizeObserver(() => {
  glassResize();
  wakeLog.resize += 1;
  glassWake();
}).observe(slab);
window.addEventListener("resize", () => {
  glassResize();
  wakeLog.resize += 1;
  glassWake();
});
ui.body.addEventListener("scroll", scheduleCardMeasure, { passive: true });
glassWake();
var backdropTimer = null;
var BACKDROP_REFRESH_MS = 120;
function startDesktopWindowFallback() {
  if (backdropTimer) return;
  log("背景：使用桌面窗口采集，失败时读取壁纸");
  refreshBackdrop();
  backdropTimer = setInterval(() => {
    if (!document.hidden && glass) refreshBackdrop();
  }, BACKDROP_REFRESH_MS);
}
var backdropStarting = false;
var captureRecoveryTimer = null;
var captureRetryDelay = 1000;
var hadLiveCapture = false;
function scheduleCaptureRecovery() {
  if (captureRecoveryTimer || desktopStreamOn || backdropStarting) return;
  captureRecoveryTimer = setTimeout(() => {
    captureRecoveryTimer = null;
    if (document.hidden || backdropBusy) {
      scheduleCaptureRecovery();
      return;
    }
    startBackdropCapture();
  }, captureRetryDelay);
  captureRetryDelay = Math.min(8000, captureRetryDelay * 2);
}
async function startBackdropCapture() {
  if (!glass || glass.state.dwmBackdrop || backdropStarting || desktopStreamOn) return;
  if (backdropBusy) {
    scheduleCaptureRecovery();
    return;
  }
  if (captureRecoveryTimer) {
    clearTimeout(captureRecoveryTimer);
    captureRecoveryTimer = null;
  }
  if (backdropTimer) {
    clearInterval(backdropTimer);
    backdropTimer = null;
  }
  backdropStarting = true;
  try {
    const stream = await window.mouseApi.startDesktopStream?.();
    if (stream?.ok && stream.method === "DESKTOP") {
      const info = await window.mouseApi.info().catch(() => null);
      noteScale(info);
      const display = info?.display;
      desktopDisplay = display && stream.region ? { ...stream.region } : display;
      pushedRegion = desktopDisplay?.width > 0 ? desktopDisplay : null;
      desktopStreamOn = true;
      hadLiveCapture = true;
      captureRetryDelay = 1000;
      log("背景：仅采集桌面壳层，不采集其他应用窗口或系统光标");
      glassWake();
      void pumpDesktopFrame();
      return;
    }
  } catch (error) {
    log("实时桌面采集不可用：" + error.message);
  } finally {
    backdropStarting = false;
  }
  // Keep the last live frame during a display mode change. A wallpaper image
  // must not replace the real desktop after a previously successful capture.
  if (!hadLiveCapture) startDesktopWindowFallback();
  scheduleCaptureRecovery();
}
(async () => {
  if (!glass) return;
  const info = await window.mouseApi.info().catch(() => null);
  noteScale(info);
  if (info && info.backdropMaterial && info.backdropMaterial !== "none") {
    glass.state.dwmBackdrop = 1;
    glassDirty = true;
    glassWake();
    log(`\u80CC\u666F\uFF1A\u7CFB\u7EDF\u6750\u8D28 ${info.backdropMaterial}\uFF08DWM \u5408\u6210\u6A21\u7CCA\uFF0C\u5DF2\u505C\u7528\u622A\u56FE\u4E0E\u5B9E\u65F6\u6D41\uFF09`);
    return;
  }
  startBackdropCapture();
})();
window.mouseApi.onMoved?.(() => {
  refreshDesktopRegion();
  updateBackdropMapping();
  wakeLog.move += 1;
  glassWake();
  if (desktopStreamOn) pumpDesktopFrame();
});
window.mouseApi.onScale?.((scaleFactor) => {
  if (!(scaleFactor > 0)) return;
  cssToDip = 1 / scaleFactor;
  log(`\u7F29\u653E\u53D8\u66F4\uFF1A${Math.round(scaleFactor * 100)}%`);
  refreshDesktopRegion();
  updateBackdropMapping();
  glassWake();
});
var REGION_PAD = 48;
let cssToDip = 1;
function noteScale(info) {
  const s = info && info.display && info.display.scaleFactor;
  if (s > 0) cssToDip = 1 / s;
  if (!authoredBounds && info?.bounds) authoredBounds = info.bounds;
}
function dipPx(css) {
  return (Number(css) || 0) * cssToDip;
}
// The capture rectangle main says the frames cover, in DIP.
//
// MAIN IS THE AUTHORITY. This used to be derived here from screenX/outerWidth/outerHeight, which
// duplicated the arithmetic in main.cjs and only happened to agree with it at 100% desktop scale.
// The streamer captures PHYSICAL pixels, so at 125% the texture covered a rectangle smaller than
// the one this function assumed, and the shader stretched it across the panel -- a uniform 1.56x
// zoom, reported as "背景跟套了个放大镜一样". Two derivations of the same rectangle cannot be kept
// in step across a unit boundary; one authority can.
var pushedRegion = null;
function desktopRegionNow() {
  if (!desktopStreamOn) return null;
  if (pushedRegion && pushedRegion.width > 0 && pushedRegion.height > 0) return pushedRegion;
  // Fallback for the first frames, before main's push has arrived: the same rectangle derived
  // locally. Only used to avoid a null mapping on launch.
  const screenW = window.screen?.width || 2560;
  const screenH = window.screen?.height || 1440;
  let x = Math.round(window.screenX - REGION_PAD);
  let y = Math.round(window.screenY - REGION_PAD);
  let w = Math.round(window.outerWidth + REGION_PAD * 2);
  let h2 = Math.round(dipPx(regionMaxHeight()) + REGION_PAD * 2);
  if (x < 0) {
    w += x;
    x = 0;
  }
  if (y < 0) {
    h2 += y;
    y = 0;
  }
  if (x + w > screenW) w = screenW - x;
  if (y + h2 > screenH) h2 = screenH - y;
  if (w < 1 || h2 < 1) return null;
  return { x, y, width: w, height: h2 };
}
function regionMaxHeight() {
  return Math.max(
    cssToDip > 0 ? Math.round((window.outerHeight || 0) / cssToDip) : window.outerHeight || 0,
    measuredExpandedH || 0,
    measuredCollapsedH || 0,
    91
  );
}
function refreshDesktopRegion() {
  const r = desktopRegionNow();
  if (r) desktopDisplay = r;
}
// Main says where the capture rectangle is; keep the mapping in step with it.
//
// This is the channel that removes the second derivation. It fires on every region write, which
// includes the first frames after startup and every drag -- exactly the moments when the panel and
// the texture can disagree about their aspect ratio.
window.mouseApi.onDesktopRegion?.((rect) => {
  if (!rect || !(rect.width > 0) || !(rect.height > 0)) return;
  pushedRegion = rect;
  desktopDisplay = rect;
  // DO NOT re-label the texture that is already on screen.
  //
  // This used to rewrite backdropTex.display here, and that one line was the drag misalignment.
  // The region is pushed the moment the window moves, but the pixels in the texture are still from
  // the PREVIOUS region -- the helper has not produced a frame for the new one yet. Re-labelling
  // them made the shader claim that an image of the old location covered the new one, so every
  // feature inside the panel appeared displaced by exactly the distance the window had moved in one
  // frame, growing with drag speed.
  //
  // The region of the on-screen texture is set in exactly one place: pumpDesktopFrame(), from the
  // region that arrives WITH each frame. A push only tells the helper where to look next.
  //
  // updateBackdropMapping() still runs: the shader needs a redraw so the panel keeps up with the
  // window, and the mapping it computes uses the texture's own region.
  updateBackdropMapping();
  glassDirty = true;
});
// A fullscreen app took the screen, or gave it back. The helper stops capturing on the way in,
// so there is nothing to poll for; on the way out, both the pump and the draw loop restart here.
window.mouseApi.onFrozen?.((state) => {
  const now = !!(state && state.frozen);
  if (now === backdropFrozen) return;
  backdropFrozen = now;
  document.body.classList.toggle("frozen", now);
  log(now ? `\u80CC\u666F\uFF1A\u5DF2\u51BB\u7ED3\uFF08${state && state.why === "d3d-fullscreen" ? "\u72EC\u5360\u5168\u5C4F\u6E38\u620F" : "\u5168\u5C4F\u5E94\u7528"}\uFF09\uFF0C\u9000\u51FA\u540E\u81EA\u52A8\u6062\u590D` : "\u80CC\u666F\uFF1A\u5DF2\u6062\u590D");
  if (now) {
    if (glassRaf !== null) {
      cancelAnimationFrame(glassRaf);
      glassRaf = null;
    }
  } else {
    // Resume: force a pump immediately rather than waiting out an interval, so the first frame
    // after the game is already current by the time the panel is visible again.
    lastPumpAt = 0;
    glassDirty = true;
    glassWake();
    if (desktopStreamOn) {
      pumpDesktopFrame();
      scheduleStreamPoll();
    }
  }
});
// The session was unlocked and main dropped the desktop stream: a helper started while the
// machine was locked had captured the SECURE desktop, which never updates again (DXGI hands over
// one frame there and then goes quiet without erroring). Re-running the start path is the same
// recovery as relaunching the app, which is what the user had to do by hand.
window.mouseApi.onRestartStream?.(() => {
  log("\u80CC\u666F\uFF1A\u89E3\u9501\u540E\u91CD\u542F\u684C\u9762\u6D41");
  desktopStreamOn = false;
  backdropFrozen = false;
  document.body.classList.remove("frozen");
  startBackdropCapture();
});
document.addEventListener("visibilitychange", () => {
  if (!document.hidden) {
    // Windows/Chromium may suspend timers while hidden. Refresh immediately
    // and re-arm the device poller when the panel becomes visible.
    touch();
    glassWake();
    if (!desktopStreamOn && !glass?.state.dwmBackdrop) {
      void startBackdropCapture();
    } else if (desktopStreamOn) {
      void pumpDesktopFrame();
    }
  }
});
var backdropTex = null;
var desktopStreamOn = false;
var desktopDisplay = null;
var desktopFrames = 0;
var decodeBusy = false;
var backdropFrameAge = 0;
var dragVelocity = { x: 0, y: 0 };
var lastWinPos = null;
var lastWinPosAt = 0;
var lastDrawWinX = NaN;
var lastDrawWinY = NaN;
/** The window rectangle main last placed the window at, in DIP. Null until the first write.
 *
 *  window.screenX/screenY are updated by the window server ASYNCHRONOUSLY, so for a frame or two
 *  after a setBounds they still report the previous position. During a drag that lag is the whole
 *  misalignment: the shader would place the backdrop as if the panel were where it used to be,
 *  while the texture already covered the new rectangle, displacing everything inside the panel by
 *  the distance moved in that frame. Main sends the authored rectangle on every write, so the
 *  mapping never has to ask a source that can be behind. */
/** Window bounds sent by the main process in device-independent screen coordinates. */
var authoredBounds = null;
var pendingDragBounds = null;
var lastSurfaceEpoch = 0;
function revealAfterLayout(rect) {
  if (!rect.epoch || rect.epoch <= lastSurfaceEpoch) return;
  lastSurfaceEpoch = rect.epoch;
  const target = rect.host || rect;
  function checkSize() {
    if (rect.epoch !== lastSurfaceEpoch) return;
    if (Math.abs(dipPx(window.innerWidth) - target.width) > 2 ||
        Math.abs(dipPx(window.innerHeight) - target.height) > 2) {
      if (performance.now() < deadline) requestAnimationFrame(checkSize);
      return;
    }
    requestAnimationFrame(() => {
      if (rect.epoch === lastSurfaceEpoch) window.mouseApi.surfaceReady(rect.epoch);
    });
  }
  const deadline = performance.now() + 130;
  requestAnimationFrame(checkSize);
}
var dragSize = null;
function lockDragSize() {
  if (dragSize) return;
  const {width, height} = slab.getBoundingClientRect();
  dragSize = {width, height};
  slab.style.width = width + "px";
  slab.style.height = height + "px";
}
function releaseDragSize() {
  if (!dragSize || panelDragging || authoredBounds?.host) return;
  // The native window may still be at work-area size while release is in flight.
  if (Math.abs(window.innerWidth - dragSize.width) > 2 ||
      Math.abs(window.innerHeight - dragSize.height) > 2) return;
  slab.style.removeProperty("width");
  slab.style.removeProperty("height");
  dragSize = null;
}
window.addEventListener("resize", releaseDragSize);
window.mouseApi.onBounds?.((rect) => {
  if (!rect || !Number.isFinite(rect.x) || !Number.isFinite(rect.y)) return;
  pendingDragBounds = rect.host ? rect : null;
  if (!rect.host || !authoredBounds?.host || backdropFrozen) applyPanelBounds(rect);
  glassWake();
});
function applyPanelBounds(rect) {
  pendingDragBounds = null;
  const wasHosted = !!authoredBounds?.host;
  if (rect.host) {
    if (!dragSize || authoredBounds?.height !== rect.height || !wasHosted) {
      dragSize = { width: rect.width / cssToDip, height: rect.height / cssToDip };
      slab.style.width = dragSize.width + "px";
      slab.style.height = dragSize.height + "px";
    }
    slab.style.left = (rect.x - rect.host.x) / cssToDip + "px";
    slab.style.top = (rect.y - rect.host.y) / cssToDip + "px";
  } else {
    if (wasHosted) {
      for (const key of ["left", "top"]) slab.style.removeProperty(key);
    }
    if (dragSize && rect.height) {
      dragSize.height = rect.height / cssToDip;
      slab.style.height = dragSize.height + "px";
    }
  }
  authoredBounds = rect;
  if (!rect.host) releaseDragSize();
  revealAfterLayout(rect);
  glassDirty = true;
}
