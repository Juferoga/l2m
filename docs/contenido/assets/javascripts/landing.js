(() => {
  const VERTICE = "attribute vec2 a;void main(){gl_Position=vec4(a,0.0,1.0);}";

  const FRAGMENTO = `
precision mediump float;
uniform vec2 r;
uniform float t;
uniform vec3 fondo;
uniform vec3 tinta;
uniform float fuerza;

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
  float k = line * (0.15 + 0.21 * order + 0.27 * sweep) * fade * fuerza;
  gl_FragColor = vec4(mix(fondo, tinta, k), 1.0);
}
`;

  const CUADRO_MS = 33;
  const MAX_DPR = 1.5;
  const TIEMPO_QUIETO = 42;

  const rgb = (valor, respaldo) => {
    const m = /^#?([0-9a-f]{6})$/i.exec(valor.trim());
    const n = parseInt(m ? m[1] : respaldo, 16);
    return [(n >> 16) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
  };

  const programa = (gl) => {
    const prog = gl.createProgram();
    for (const [tipo, fuente] of [
      [gl.VERTEX_SHADER, VERTICE],
      [gl.FRAGMENT_SHADER, FRAGMENTO],
    ]) {
      const shader = gl.createShader(tipo);
      if (!shader) return null;
      gl.shaderSource(shader, fuente);
      gl.compileShader(shader);
      gl.attachShader(prog, shader);
    }
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return null;
    gl.useProgram(prog);
    return prog;
  };

  const iniciar = (lienzo) => {
    if (lienzo.dataset.activo) return;
    const gl = lienzo.getContext("webgl", { antialias: false });
    if (!gl) return;
    const prog = programa(gl);
    if (!prog) return;
    lienzo.dataset.activo = "1";

    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const posicion = gl.getAttribLocation(prog, "a");
    gl.enableVertexAttribArray(posicion);
    gl.vertexAttribPointer(posicion, 2, gl.FLOAT, false, 0, 0);
    const resolucion = gl.getUniformLocation(prog, "r");
    const tiempo = gl.getUniformLocation(prog, "t");
    const fondo = gl.getUniformLocation(prog, "fondo");
    const tinta = gl.getUniformLocation(prog, "tinta");
    const fuerza = gl.getUniformLocation(prog, "fuerza");
    const seccion = lienzo.closest(".l2m-portada") || document.body;

    const colores = () => {
      const estilo = getComputedStyle(seccion);
      gl.uniform3fv(fondo, rgb(estilo.getPropertyValue("--l2m-portada-fondo"), "f5f5f2"));
      gl.uniform3fv(tinta, rgb(estilo.getPropertyValue("--l2m-portada-tinta"), "0e0e0e"));
      gl.uniform1f(fuerza, parseFloat(estilo.getPropertyValue("--l2m-portada-fuerza")) || 1);
    };
    colores();

    const quieto = matchMedia("(prefers-reduced-motion: reduce)");
    const origen = performance.now();
    let visible = true;
    let cuadro = 0;
    let ultimo = -CUADRO_MS;

    const pintar = (ahora) => {
      const dpr = Math.min(devicePixelRatio || 1, MAX_DPR);
      const ancho = Math.max(1, Math.round(lienzo.clientWidth * dpr));
      const alto = Math.max(1, Math.round(lienzo.clientHeight * dpr));
      if (lienzo.width !== ancho || lienzo.height !== alto) {
        lienzo.width = ancho;
        lienzo.height = alto;
        gl.viewport(0, 0, ancho, alto);
      }
      gl.uniform2f(resolucion, ancho, alto);
      gl.uniform1f(tiempo, quieto.matches ? TIEMPO_QUIETO : (ahora - origen) / 1000);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      lienzo.classList.add("l2m-portada__lienzo--listo");
    };

    const bucle = (ahora) => {
      cuadro = 0;
      if (!lienzo.isConnected) return;
      if (ahora - ultimo >= CUADRO_MS) {
        ultimo = ahora;
        pintar(ahora);
      }
      seguir();
    };

    const seguir = () => {
      if (!cuadro && visible && !quieto.matches && lienzo.isConnected) cuadro = requestAnimationFrame(bucle);
    };

    const observador = new IntersectionObserver(([entrada]) => {
      visible = Boolean(entrada && entrada.isIntersecting);
      seguir();
    });
    observador.observe(lienzo);

    const redimensionar = () => {
      if (!lienzo.isConnected) {
        removeEventListener("resize", redimensionar);
        observador.disconnect();
        return;
      }
      if (quieto.matches) pintar(performance.now());
    };
    addEventListener("resize", redimensionar);
    const tema = new MutationObserver(() => {
      if (!lienzo.isConnected) {
        tema.disconnect();
        return;
      }
      colores();
      pintar(performance.now());
    });
    tema.observe(document.body, { attributes: true, attributeFilter: ["data-md-color-scheme"] });
    quieto.addEventListener("change", () => {
      if (lienzo.isConnected) {
        pintar(performance.now());
        seguir();
      }
    });

    pintar(performance.now());
    seguir();
  };

  document.querySelectorAll(".l2m-portada__lienzo").forEach(iniciar);
})();
