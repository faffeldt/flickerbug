// Draws an animation on the GPU: first one pixel per LED into a texture, then that texture as dots.

const ROW = 4096; // Same as in glsl.rs.
const MAX_CANVAS = 4096;
const MIN_CIRCLE_PITCH = 3;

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
uniform bool ring;
in vec3 color;
flat in float diameter;
out vec4 result;
void main() {
  float extent = ring ? max(diameter * 1.4, 12.0) : max(diameter, 1.0);
  float distance = length(gl_PointCoord - 0.5) * extent;
  float alpha = ring || pitch >= ${MIN_CIRCLE_PITCH}.0 ? clamp(extent / 2.0 - distance + 0.5, 0.0, 1.0) : 1.0;
  if (ring) alpha *= clamp(distance - extent / 2.0 + max(extent * 0.08, 1.5) + 0.5, 0.0, 1.0);
  result = vec4((ring ? vec3(1) : color) * alpha, alpha);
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

  const [COLORS, POSITIONS, BITMAPS] = [0, 1, 2];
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

  const dots = program(DOT, DOT_COLOR);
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
    // Returns the colour of the chosen LED.
    draw({ t, progress, params, chosen, shown, colors }) {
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

      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.viewport(0, 0, canvas.width, canvas.height);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.enable(gl.BLEND);
      gl.useProgram(dots.program);
      const dot = dots.uniforms;
      gl.uniform1i(dot.colors, COLORS);
      gl.uniform1i(dot.positions, POSITIONS);
      gl.uniform1i(dot.arranged, shown.arranged ? 1 : 0);
      gl.uniform2f(dot.size, width, height);
      gl.uniform1f(dot.pitch, pitch);
      gl.uniform1f(dot.dot_size, shown.dot);
      gl.uniform1i(dot.chosen, -1);
      gl.uniform1i(dot.ring, 0);
      gl.drawArrays(gl.POINTS, 0, scene.leds);
      if (!ring) return null;
      gl.uniform1i(dot.chosen, chosen);
      gl.uniform1i(dot.ring, 1);
      gl.drawArrays(gl.POINTS, chosen, 1);
      return color;
    },
  };
}
