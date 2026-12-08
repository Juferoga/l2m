import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, afterNextRender, inject, input, viewChild } from '@angular/core';

const VERTEX = 'attribute vec2 a;void main(){gl_Position=vec4(a,0.0,1.0);}';

const FRAGMENT = `
precision mediump float;
uniform vec2 r;
uniform float t;

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }

float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}

float fbm(vec2 p) {
  float v = 0.0;
  float a = 0.5;
  for (int i = 0; i < 4; i++) {
    v += a * noise(p);
    p *= 2.03;
    a *= 0.5;
  }
  return v;
}

void main() {
  vec2 uv = gl_FragCoord.xy / r;
  vec2 p = vec2(uv.x * r.x / r.y, uv.y);
  float order = smoothstep(0.2, 0.92, uv.x);
  float drift = fbm(p * 1.8 + vec2(t * 0.025, -t * 0.012));
  float y = p.y + (1.0 - order) * (drift - 0.5) * 1.1;
  float line = smoothstep(0.455, 0.5, abs(fract(y * 26.0) - 0.5));
  float sweep = exp(-pow((uv.x - (fract(t * 0.035) * 1.4 - 0.2)) * 7.0, 2.0));
  float fade = 0.45 + 0.55 * smoothstep(0.05, 0.75, uv.y);
  float c = 0.055 + line * (0.14 + 0.2 * order + 0.26 * sweep) * fade;
  gl_FragColor = vec4(vec3(c), 1.0);
}
`;

const MAX_DPR = 1.5;
const STILL_TIME = 42;
const ORIGIN = performance.now();

@Component({
  selector: 'mg-shader-backdrop',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: '<canvas #canvas aria-hidden="true"></canvas>',
  styles: `
    :host {
      position: absolute;
      inset: 0;
      display: block;
      background: var(--mg-ink);
      pointer-events: none;
    }

    canvas {
      display: block;
      width: 100%;
      height: 100%;
    }
  `,
})
export class ShaderBackdrop {
  readonly frameMs = input(33);

  private readonly canvas = viewChild.required<ElementRef<HTMLCanvasElement>>('canvas');
  private frame = 0;

  constructor() {
    inject(DestroyRef).onDestroy(() => cancelAnimationFrame(this.frame));
    afterNextRender(() => this.start(this.canvas().nativeElement));
  }

  private start(canvas: HTMLCanvasElement): void {
    const gl = canvas.getContext('webgl', { antialias: false });
    if (!gl) return;
    const program = this.program(gl);
    if (!program) return;

    const buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const position = gl.getAttribLocation(program, 'a');
    gl.enableVertexAttribArray(position);
    gl.vertexAttribPointer(position, 2, gl.FLOAT, false, 0, 0);

    const resolution = gl.getUniformLocation(program, 'r');
    const time = gl.getUniformLocation(program, 't');
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const frameMs = this.frameMs();
    let last = -frameMs;

    const draw = (now: number) => {
      this.frame = requestAnimationFrame(draw);
      if (now - last < frameMs) return;
      last = now;
      const dpr = Math.min(devicePixelRatio || 1, MAX_DPR);
      const width = Math.max(1, Math.round(canvas.clientWidth * dpr));
      const height = Math.max(1, Math.round(canvas.clientHeight * dpr));
      if (canvas.width !== width || canvas.height !== height) {
        canvas.width = width;
        canvas.height = height;
        gl.viewport(0, 0, width, height);
      }
      gl.uniform2f(resolution, width, height);
      gl.uniform1f(time, still ? STILL_TIME : (now - ORIGIN) / 1000);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      if (still) cancelAnimationFrame(this.frame);
    };
    this.frame = requestAnimationFrame(draw);
  }

  private program(gl: WebGLRenderingContext): WebGLProgram | null {
    const program = gl.createProgram();
    for (const [type, source] of [
      [gl.VERTEX_SHADER, VERTEX],
      [gl.FRAGMENT_SHADER, FRAGMENT],
    ] as const) {
      const shader = gl.createShader(type);
      if (!shader) return null;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return null;
    gl.useProgram(program);
    return program;
  }
}
