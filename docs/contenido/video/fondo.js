(() => {
  const lienzo = document.querySelector(".fondo");
  if (!lienzo) return;
  const ctx = lienzo.getContext("2d");
  const quieto = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const lineas = () => Math.max(5, Math.round(alto / 11));
  let ancho = 0, alto = 0, dpr = 1;

  const medir = () => {
    dpr = Math.min(devicePixelRatio || 1, 1.5);
    ancho = lienzo.clientWidth; alto = lienzo.clientHeight;
    lienzo.width = Math.round(ancho * dpr); lienzo.height = Math.round(alto * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  };

  const dibujar = (t) => {
    ctx.clearRect(0, 0, ancho, alto);
    ctx.lineWidth = 1;
    const LINEAS = lineas();
    for (let i = 0; i < LINEAS; i++) {
      const base = alto * (0.08 + 0.84 * (i / (LINEAS - 1)));
      ctx.strokeStyle = `rgba(245, 245, 242, ${0.07 + 0.05 * Math.sin(i * 1.7)})`;
      ctx.beginPath();
      for (let x = 0; x <= ancho; x += 8) {
        const u = x / ancho;
        const enredo = Math.pow(1 - u, 2.2);
        const y = base
          + enredo * alto * 0.22 * Math.sin(u * 9 + i * 0.9 + t * 0.00035)
          + enredo * alto * 0.10 * Math.sin(u * 23 - i * 1.3 - t * 0.0005);
        x === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y);
      }
      ctx.stroke();
    }
  };

  let ultimo = 0;
  const ciclo = (t) => {
    if (t - ultimo > 33) { dibujar(t); ultimo = t; }
    requestAnimationFrame(ciclo);
  };

  medir();
  addEventListener("resize", () => { medir(); dibujar(performance.now()); });
  if (quieto) dibujar(0); else requestAnimationFrame(ciclo);
})();
