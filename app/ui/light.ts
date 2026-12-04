/** Draws the glow. The picture is blurry, so it is drawn small and stretched. */
export interface LightFrame {
  colors: [number, number, number][];
  thickness: number;
  glow: number;
  brightness: number;
  saturation: number;
  corner: number;
  /** How far the colors have moved around the border, in turns. */
  flow: number;
  /** 0 to 1. Fades the light out. */
  fade: number;
  /** 0 to 1. Pushes the light forward. */
  pulse: number;
}

export const SCALE = 0.4;
const MAX_COLORS = 5;

const VERTEX = `#version 300 es
void main() {
  vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}`;

const FRAGMENT = `#version 300 es
precision highp float;
uniform vec2 size;
uniform vec3 colors[${MAX_COLORS}];
uniform int count;
uniform float thickness, glow, brightness, saturation, corner, flow, fade, pulse;
out vec4 result;

// Distance to the edge of a rounded rectangle. Negative inside.
float edge(vec2 p, vec2 halfSize, float r) {
  vec2 q = abs(p) - halfSize + r;
  return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

// Position along the border, 0 to 1, clockwise.
float around(vec2 p, vec2 halfSize) {
  vec2 n = p / halfSize;
  float total = 4.0 * (halfSize.x + halfSize.y);
  float w = 2.0 * halfSize.x, h = 2.0 * halfSize.y;
  if (abs(n.x) > abs(n.y)) {
    return n.x > 0.0 ? (w + (halfSize.y - p.y)) / total : (2.0 * w + h + (halfSize.y + p.y)) / total;
  }
  return n.y > 0.0 ? (halfSize.x + p.x) / total : (w + h + (halfSize.x - p.x)) / total;
}

void main() {
  vec2 halfSize = size * 0.5;
  vec2 p = gl_FragCoord.xy - halfSize;
  float inside = -edge(p, halfSize, min(corner, min(halfSize.x, halfSize.y)));
  float reach = thickness * (1.0 + 0.6 * pulse);
  float spread = max(glow * (1.0 + 0.4 * pulse), 1.0);
  float band = 1.0 - smoothstep(reach * 0.4, reach, inside);
  float halo = exp(-max(inside, 0.0) * 2.2 / spread);
  float alpha = clamp((0.55 * band + 0.75 * halo) * brightness * (1.0 + 0.5 * pulse) * fade, 0.0, 1.0);
  if (alpha < 0.004) { result = vec4(0.0); return; }
  float at = fract(around(p, halfSize) + flow) * float(count);
  int first = int(at) % count;
  vec3 color = mix(colors[first], colors[(first + 1) % count], smoothstep(0.0, 1.0, fract(at)));
  float gray = dot(color, vec3(0.2126, 0.7152, 0.0722));
  color = clamp(mix(vec3(gray), color, saturation), 0.0, 1.0);
  // A little noise hides bands in the dark part of the glow.
  alpha += (fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453) - 0.5) / 255.0;
  result = vec4(color * alpha, alpha);
}`;

export class Light {
  private gl: WebGL2RenderingContext;
  private at: Record<string, WebGLUniformLocation | null> = {};

  constructor(private canvas: HTMLCanvasElement) {
    const gl = canvas.getContext('webgl2', {
      alpha: true,
      antialias: false,
      depth: false,
      powerPreference: 'low-power',
    });
    if (!gl) throw new Error('WebGL2 is not available');
    this.gl = gl;
    const program = gl.createProgram();
    for (const [type, source] of [
      [gl.VERTEX_SHADER, VERTEX],
      [gl.FRAGMENT_SHADER, FRAGMENT],
    ] as const) {
      const shader = gl.createShader(type);
      if (!shader) throw new Error('WebGL2 was lost');
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS) && !gl.isContextLost())
        throw new Error(gl.getShaderInfoLog(shader) ?? 'shader error');
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    gl.useProgram(program);
    for (const name of [
      'size',
      'colors',
      'count',
      'thickness',
      'glow',
      'brightness',
      'saturation',
      'corner',
      'flow',
      'fade',
      'pulse',
    ])
      this.at[name] = gl.getUniformLocation(program, name);
  }

  draw(frame: LightFrame) {
    const { gl, at, canvas } = this;
    const width = Math.max(1, Math.round(innerWidth * SCALE));
    const height = Math.max(1, Math.round(innerHeight * SCALE));
    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
      gl.viewport(0, 0, width, height);
    }
    const colors = frame.colors.slice(0, MAX_COLORS);
    gl.uniform2f(at.size ?? null, width, height);
    gl.uniform3fv(
      at.colors ?? null,
      colors.flat().map((v) => v / 255),
    );
    gl.uniform1i(at.count ?? null, colors.length);
    for (const name of ['thickness', 'glow', 'corner'] as const)
      gl.uniform1f(at[name] ?? null, frame[name] * SCALE);
    for (const name of ['brightness', 'saturation', 'flow', 'fade', 'pulse'] as const)
      gl.uniform1f(at[name] ?? null, frame[name]);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
}
