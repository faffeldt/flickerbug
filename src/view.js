// Draws an animation on the GPU: first one pixel per LED into a texture, then that texture as dots.

const ROW = 4096; // Same as in glsl.rs.
const MAX_CANVAS = 4096;
const MIN_CIRCLE_PITCH = 3;
const DOT_SHARE = 0.75; // Of the space per LED, same as DOT in layout.rs.
const BODY = 0.35; // Brightness of a square around a round pixel.
const GLOW = 1.2;
const GLOW_SIGMA = 0.55; // Both of the space per LED.
const DIFFUSER_SIGMA = 0.45;
const DIFFUSER_HAZE = 0.03; // The plastic itself is visible in the dark.
const BLUR_PITCH = 8; // A blur needs no more pixels per LED than this.
const MAX_BLUR = 1024;

const CORNERS = `#version 300 es
void main() { gl_Position = vec4(gl_VertexID == 1 ? 3 : -1, gl_VertexID == 2 ? 3 : -1, 0, 1); }`;

const DOT = `#version 300 es
precision highp float;
precision highp sampler2D;
uniform sampler2D colors, positions;
uniform bool arranged;
uniform vec2 size;
uniform float pitch, dot_size;
uniform int chosen;
out vec3 color;
flat out float diameter;
void main() {
  int i = gl_VertexID;
  ivec2 at = ivec2(i % ${ROW}, i / ${ROW});
  int width = int(size.x);
  vec2 position = arranged ? texelFetch(positions, at, 0).xy : vec2(i % width, i / width);
  vec2 clip = (position + 0.5) / size * 2.0 - 1.0;
  color = texelFetch(colors, at, 0).rgb;
  diameter = pitch * dot_size;
  gl_Position = vec4(clip.x, -clip.y, 0, 1);
  gl_PointSize = i == chosen ? max(diameter * 1.4, 12.0) : pitch < ${MIN_CIRCLE_PITCH}.0 ? pitch : max(diameter, 1.0);
}`;

const DOT_COLOR = `#version 300 es
precision highp float;
uniform float pitch;
uniform bool ring, square, circle, glow;
in vec3 color;
flat in float diameter;
out vec4 result;
float inside(float extent, float distance) { return clamp(extent / 2.0 - distance + 0.5, 0.0, 1.0); }
void main() {
  float extent = ring ? max(diameter * 1.4, 12.0) : max(diameter, 1.0);
  vec2 offset = abs(gl_PointCoord - 0.5) * extent;
  float distance = length(offset);
  float disc = inside(extent, distance);
  if (ring) {
    result = vec4(disc * clamp(distance - extent / 2.0 + max(extent * 0.08, 1.5) + 0.5, 0.0, 1.0));
    return;
  }
  if (pitch < ${MIN_CIRCLE_PITCH}.0) {
    result = vec4(color, 1);
    return;
  }
  float box = inside(extent, max(offset.x, offset.y));
  float light = !circle ? box : square ? max(disc, box * ${BODY}) : disc;
  float brightest = max(color.r, max(color.g, color.b));
  float core = glow ? 0.6 * (1.0 - smoothstep(0.0, 0.4, distance / extent)) : 0.0;
  result = vec4(mix(color, vec3(brightest), core) * light, circle && !square ? disc : box);
}`;

// One direction of a Gaussian blur. `lod` picks a smaller version of the picture, so no light gets lost.
const BLUR = `#version 300 es
precision highp float;
uniform sampler2D picture;
uniform vec2 size, direction;
uniform float sigma, lod;
out vec4 result;
void main() {
  int reach = int(ceil(sigma * 2.5));
  vec3 sum = vec3(0);
  float total = 0.0;
  for (int i = -reach; i <= reach; i++) {
    float weight = exp(-0.5 * float(i * i) / (sigma * sigma));
    sum += textureLod(picture, (gl_FragCoord.xy + direction * float(i)) / size, lod).rgb * weight;
    total += weight;
  }
  result = vec4(sum / total, 1);
}`;

const COMBINE = `#version 300 es
precision highp float;
uniform sampler2D sharp, soft;
uniform vec2 size;
uniform float sharp_part, soft_part, haze;
out vec4 result;
void main() {
  vec2 at = gl_FragCoord.xy / size;
  vec3 light = texture(sharp, at).rgb * sharp_part + texture(soft, at).rgb * soft_part + haze;
  // Too bright light keeps its hue instead of turning white.
  result = vec4(light / max(1.0, max(light.r, max(light.g, light.b))), 1);
}`;

export function createView(canvas) {
  const gl = canvas.getContext("webgl2", { antialias: false, powerPreference: "low-power" });
  if (!gl) return null;

  function program(vertex, fragment) {
    const result = gl.createProgram();
    for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) {
      const shader = gl.createShader(type);
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(result, shader);
      gl.deleteShader(shader);
    }
    gl.linkProgram(result);
    if (!gl.getProgramParameter(result, gl.LINK_STATUS) && !gl.isContextLost()) {
      const logs = gl.getAttachedShaders(result).map((shader) => gl.getShaderInfoLog(shader));
      throw new Error(`The GPU refused the shader. ${logs.join("\n")}${gl.getProgramInfoLog(result)}`);
    }
    const uniforms = {};
    for (let i = 0; i < gl.getProgramParameter(result, gl.ACTIVE_UNIFORMS); i++) {
      const { name } = gl.getActiveUniform(result, i);
      uniforms[name] = gl.getUniformLocation(result, name);
    }
    return { program: result, uniforms };
  }

  function texture(unit) {
    gl.activeTexture(gl.TEXTURE0 + unit);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  }

  // Fills up the last line, because textures are rectangles.
  function upload(unit, internal, format, type, List, values, perPixel) {
    const height = Math.max(1, Math.ceil(values.length / perPixel / ROW));
    const data = new List(ROW * height * perPixel);
    data.set(values);
    gl.activeTexture(gl.TEXTURE0 + unit);
    gl.texImage2D(gl.TEXTURE_2D, 0, internal, ROW, height, 0, format, type, data);
  }

  const [COLORS, POSITIONS, BITMAPS, DOTS, GLOWING, BLUR_X, BLUR_Y] = [0, 1, 2, 3, 4, 5, 6];
  [COLORS, POSITIONS, BITMAPS].forEach(texture);
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  gl.activeTexture(gl.TEXTURE0 + COLORS);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
  const target = gl.createFramebuffer();
  gl.bindFramebuffer(gl.FRAMEBUFFER, target);
  gl.framebufferTexture2D(
    gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, gl.getParameter(gl.TEXTURE_BINDING_2D), 0,
  );
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

  // A texture to draw into, which gets its size when it is used.
  function layer(unit, minFilter) {
    texture(unit);
    const self = { unit, texture: gl.getParameter(gl.TEXTURE_BINDING_2D), framebuffer: gl.createFramebuffer() };
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, minFilter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return self;
  }

  // Draws to the canvas if there is no layer.
  function drawInto(layer, width, height) {
    gl.bindFramebuffer(gl.FRAMEBUFFER, layer?.framebuffer ?? null);
    if (layer && (layer.width !== width || layer.height !== height)) {
      Object.assign(layer, { width, height });
      gl.activeTexture(gl.TEXTURE0 + layer.unit);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, layer.texture, 0);
    }
    gl.viewport(0, 0, width, height);
  }

  const dotLayer = layer(DOTS, gl.LINEAR_MIPMAP_LINEAR);
  const glowLayer = layer(GLOWING, gl.LINEAR_MIPMAP_LINEAR);
  const blurX = layer(BLUR_X, gl.LINEAR);
  const blurY = layer(BLUR_Y, gl.LINEAR);

  const dots = program(DOT, DOT_COLOR);
  const blurring = program(CORNERS, BLUR);
  const combining = program(CORNERS, COMBINE);
  let leds = null;
  let source = null;
  let scene = null;

  // Rows of the texture that are not full need their own upload.
  function uploadColors(colors) {
    const rows = Math.floor(scene.leds / ROW);
    const rest = scene.leds % ROW;
    const put = (y, width, height, from) =>
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, y, width, height, gl.RGBA, gl.UNSIGNED_BYTE, colors, from * 4);
    gl.activeTexture(gl.TEXTURE0 + COLORS);
    if (rows) put(0, ROW, rows, 0);
    if (rest) put(rows, rest, 1, rows * ROW);
  }

  function drawColors(t, progress, params) {
    gl.viewport(0, 0, Math.min(scene.leds, ROW), Math.ceil(scene.leds / ROW));
    gl.disable(gl.BLEND);
    gl.useProgram(leds.program);
    const at = leds.uniforms;
    gl.uniform1f(at.width, scene.width);
    gl.uniform1f(at.height, scene.height);
    gl.uniform1f(at.leds, scene.leds);
    gl.uniform1f(at.t, t);
    gl.uniform1f(at.progress, progress);
    gl.uniform1i(at.arranged, scene.positions ? 1 : 0);
    gl.uniform1i(at.positions, POSITIONS);
    gl.uniform1i(at.bitmaps, BITMAPS);
    for (const [name, value] of Object.entries(params)) {
      if (Array.isArray(value)) gl.uniform3fv(at[name] ?? null, value);
      else gl.uniform1f(at[name] ?? null, value);
    }
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  // Mixes the picture in `from` with a blurred copy of itself. `space` is the size of one LED in pixels.
  function soften(from, to, space, { sigma, sharpPart, softPart, haze }) {
    const { width, height } = from;
    const scale = Math.max(1, space / BLUR_PITCH, Math.max(width, height) / MAX_BLUR);
    const small = [width, height].map((side) => Math.max(1, Math.round(side / scale)));
    gl.disable(gl.BLEND);
    gl.activeTexture(gl.TEXTURE0 + from.unit);
    gl.generateMipmap(gl.TEXTURE_2D);

    gl.useProgram(blurring.program);
    const blur = blurring.uniforms;
    gl.uniform2f(blur.size, ...small);
    gl.uniform1f(blur.sigma, Math.max(sigma * space / scale, 0.3));
    const blurInto = (result, picture, lod, x, y) => {
      drawInto(result, ...small);
      gl.uniform1i(blur.picture, picture.unit);
      gl.uniform1f(blur.lod, lod);
      gl.uniform2f(blur.direction, x, y);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    };
    blurInto(blurX, from, Math.log2(scale), 1, 0);
    blurInto(blurY, blurX, 0, 0, 1);

    drawInto(to, width, height);
    gl.useProgram(combining.program);
    const combine = combining.uniforms;
    gl.uniform1i(combine.sharp, from.unit);
    gl.uniform1i(combine.soft, blurY.unit);
    gl.uniform2f(combine.size, width, height);
    gl.uniform1f(combine.sharp_part, sharpPart);
    gl.uniform1f(combine.soft_part, softPart);
    gl.uniform1f(combine.haze, haze);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  // The share of the space per LED that is lit, to make up for the light that a diffuser spreads into the gaps.
  function litShare({ square, round }, pitch) {
    if (pitch < MIN_CIRCLE_PITCH || !(square || round)) return 1;
    const disc = Math.PI / 4;
    const lit = !round ? 1 : square ? disc + (1 - disc) * BODY : disc;
    return lit * DOT_SHARE ** 2;
  }

  return {
    // `next` is the scene from the server plus the width and height it was made for.
    show(next) {
      if (next.shader !== source) {
        const compiled = program(CORNERS, next.shader);
        if (leds) gl.deleteProgram(leds.program);
        leds = compiled;
        source = next.shader;
      }
      scene = next;
      upload(BITMAPS, gl.R8UI, gl.RED_INTEGER, gl.UNSIGNED_BYTE, Uint8Array, new TextEncoder().encode(next.bitmaps), 1);
      upload(POSITIONS, gl.RG32F, gl.RG, gl.FLOAT, Float32Array, next.positions?.flat() ?? [], 2);
      gl.activeTexture(gl.TEXTURE0 + COLORS);
      gl.texImage2D(
        gl.TEXTURE_2D, 0, gl.RGBA8, Math.min(next.leds, ROW), Math.ceil(next.leds / ROW), 0,
        gl.RGBA, gl.UNSIGNED_BYTE, null,
      );
    },

    // `params` maps uniform names to a number or a list of three.
    // `shown` is how to lay out the dots: at their positions if `arranged`, otherwise row by row in wiring order.
    // `colors` are red, green, blue and alpha of all LEDs, if they are already known and the shader is not needed.
    // `effects` says which of `square`, `round`, `glow` and `diffuser` are on. Without a shape, LEDs have no gaps.
    // Returns the colour of the chosen LED.
    draw({ t, progress, params, chosen, shown, colors, effects }) {
      if (!scene || gl.isContextLost()) return null;
      const { width, height } = shown;
      const largest = Math.max(1, Math.floor(MAX_CANVAS / Math.max(width, height)));
      const pitch = Math.min(Math.max(1, Math.ceil(canvas.clientWidth * devicePixelRatio / width)), largest);
      if (canvas.width !== width * pitch || canvas.height !== height * pitch) {
        canvas.width = width * pitch;
        canvas.height = height * pitch;
      }

      gl.bindFramebuffer(gl.FRAMEBUFFER, target);
      if (colors) uploadColors(colors);
      else drawColors(t, progress, params);

      const color = new Uint8Array(4);
      const ring = chosen !== null && chosen < scene.leds;
      if (ring) gl.readPixels(chosen % ROW, Math.floor(chosen / ROW), 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, color);

      const { square, round, glow, diffuser } = effects;
      const hasShape = square || round;
      const space = pitch * shown.dot / DOT_SHARE;
      drawInto(glow || diffuser ? dotLayer : null, canvas.width, canvas.height);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.enable(gl.BLEND);
      gl.useProgram(dots.program);
      const dot = dots.uniforms;
      gl.uniform1i(dot.colors, COLORS);
      gl.uniform1i(dot.positions, POSITIONS);
      gl.uniform1i(dot.arranged, shown.arranged ? 1 : 0);
      gl.uniform2f(dot.size, width, height);
      gl.uniform1f(dot.pitch, pitch);
      gl.uniform1f(dot.dot_size, hasShape ? shown.dot : shown.dot / DOT_SHARE);
      gl.uniform1i(dot.square, square || !round ? 1 : 0);
      gl.uniform1i(dot.circle, round ? 1 : 0);
      gl.uniform1i(dot.glow, glow ? 1 : 0);
      gl.uniform1i(dot.chosen, -1);
      gl.uniform1i(dot.ring, 0);
      gl.drawArrays(gl.POINTS, 0, scene.leds);
      if (glow) {
        // Below a diffuser the total light stays the same, because it would be too bright to store otherwise.
        const part = diffuser ? 1 / (1 + GLOW) : 1;
        soften(dotLayer, diffuser ? glowLayer : null, space, {
          sigma: GLOW_SIGMA, sharpPart: part, softPart: GLOW * part, haze: 0,
        });
      }
      if (diffuser) {
        soften(glow ? glowLayer : dotLayer, null, space, {
          sigma: DIFFUSER_SIGMA, sharpPart: 0, softPart: 1 / litShare(effects, pitch), haze: DIFFUSER_HAZE,
        });
      }
      if (!ring) return null;
      gl.enable(gl.BLEND);
      gl.useProgram(dots.program);
      gl.uniform1i(dot.chosen, chosen);
      gl.uniform1i(dot.ring, 1);
      gl.drawArrays(gl.POINTS, chosen, 1);
      return color;
    },
  };
}
