(() => {
  const script = document.currentScript;
  const assets = new URL("../", script.src);
  const root = new URL("../", assets);
  const cargados = new Map();

  const cargar = (ruta) => {
    if (!cargados.has(ruta)) {
      cargados.set(ruta, new Promise((resolve, reject) => {
        const url = new URL(ruta, assets).href;
        const el = ruta.endsWith(".css") ? document.createElement("link") : document.createElement("script");
        if (el.tagName === "LINK") {
          el.rel = "stylesheet";
          el.href = url;
        } else {
          el.src = url;
        }
        el.onload = resolve;
        el.onerror = reject;
        document.head.appendChild(el);
      }));
    }
    return cargados.get(ruta);
  };

  const oscuro = () => document.body.getAttribute("data-md-color-scheme") === "slate";
  const quieto = () => window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const variable = (nombre, el = document.body) => getComputedStyle(el).getPropertyValue(nombre).trim();

  const alCambiarTema = (fn) => {
    const obs = new MutationObserver(fn);
    obs.observe(document.body, { attributes: true, attributeFilter: ["data-md-color-scheme"] });
    return obs;
  };

  let limpiezas = [];
  const limpiar = () => {
    limpiezas.forEach((fn) => fn());
    limpiezas = [];
  };

  const universo = async (contenedor) => {
    const lienzo = contenedor.querySelector(".l2m-universo__lienzo");
    if (!lienzo || lienzo.dataset.listo) return;
    lienzo.dataset.listo = "1";
    let datos;
    try {
      const [respuesta] = await Promise.all([
        fetch(new URL("graph.json", assets)),
        cargar("vendor/force-graph/force-graph.min.js"),
      ]);
      datos = await respuesta.json();
    } catch (error) {
      return;
    }
    contenedor.classList.add("l2m-universo--activo");
    const nodos = datos.nodos.map((n) => ({ ...n }));
    const aristas = datos.aristas.map((a) => ({ ...a }));
    const vecinos = new Map(nodos.map((n) => [n.id, new Set()]));
    aristas.forEach((a) => {
      vecinos.get(a.source).add(a.target);
      vecinos.get(a.target).add(a.source);
    });
    let foco = null;
    let colores = [];
    let tinta = "";
    let tenue = "";
    let fondo = "";
    const leerColores = () => {
      colores = datos.secciones.map((_, i) => variable(`--l2m-grafo-${Math.min(i, 7)}`));
      tinta = variable("--md-typeset-color");
      tenue = variable("--md-default-fg-color--lighter");
      fondo = variable("--md-default-bg-color");
    };
    leerColores();
    const fuente = variable("--md-text-font-family") || "sans-serif";
    const radio = (n) => 3 + Math.sqrt(n.grado) * 2.2;
    const activo = (n) => !foco || n.id === foco.id || vecinos.get(foco.id).has(n.id);
    const idDe = (x) => (typeof x === "object" ? x.id : x);
    const aristaActiva = (a) => foco && (idDe(a.source) === foco.id || idDe(a.target) === foco.id);

    const leyenda = contenedor.querySelector(".l2m-universo__leyenda");
    if (leyenda) {
      leyenda.replaceChildren(...datos.secciones.map((nombre, i) => {
        if (!nodos.some((n) => n.seccion === i)) return document.createTextNode("");
        const item = document.createElement("li");
        item.style.setProperty("--c", `var(--l2m-grafo-${Math.min(i, 7)})`);
        item.textContent = nombre;
        return item;
      }));
    }

    const grafo = ForceGraph()(lienzo)
      .graphData({ nodes: nodos, links: aristas })
      .nodeId("id")
      .nodeLabel((n) => n.titulo)
      .nodeVal((n) => 1 + n.grado)
      .nodeRelSize(4)
      .backgroundColor("rgba(0,0,0,0)")
      .linkColor((a) => (aristaActiva(a) ? tinta : tenue))
      .linkWidth((a) => (aristaActiva(a) ? 1.6 : 0.6))
      .linkDirectionalParticles(0)
      .nodeCanvasObject((n, ctx, escala) => {
        const r = radio(n);
        ctx.globalAlpha = activo(n) ? 1 : 0.18;
        ctx.beginPath();
        ctx.arc(n.x, n.y, r, 0, 2 * Math.PI);
        ctx.fillStyle = colores[n.seccion] || tinta;
        ctx.fill();
        if (foco && n.id === foco.id) {
          ctx.lineWidth = 2 / escala;
          ctx.strokeStyle = tinta;
          ctx.stroke();
        }
        if (escala > 1.1 || n.grado >= 6 || (foco && activo(n))) {
          const tam = Math.max(10 / escala, 2.6);
          ctx.font = `500 ${tam}px ${fuente}`;
          ctx.textAlign = "center";
          ctx.textBaseline = "top";
          ctx.lineWidth = 3 / escala;
          ctx.strokeStyle = fondo;
          ctx.strokeText(n.titulo, n.x, n.y + r + 1.5);
          ctx.fillStyle = tinta;
          ctx.fillText(n.titulo, n.x, n.y + r + 1.5);
        }
        ctx.globalAlpha = 1;
      })
      .nodePointerAreaPaint((n, color, ctx) => {
        ctx.fillStyle = color;
        ctx.beginPath();
        ctx.arc(n.x, n.y, radio(n) + 2, 0, 2 * Math.PI);
        ctx.fill();
      })
      .onNodeHover((n) => {
        foco = n || null;
        lienzo.style.cursor = n ? "pointer" : "";
      })
      .onNodeClick((n) => {
        window.location.href = new URL(n.url, root).href;
      });

    grafo.d3Force("charge").strength(-120).distanceMax(260);
    grafo.d3Force("link").distance(56);
    let sueltos = [];
    const gravedad = (alpha) => sueltos.forEach((n) => {
      n.vx -= n.x * 0.06 * alpha;
      n.vy -= n.y * 0.06 * alpha;
    });
    gravedad.initialize = (lista) => { sueltos = lista; };
    grafo.d3Force("gravedad", gravedad);
    if (quieto()) {
      grafo.warmupTicks(300).cooldownTicks(0).enableNodeDrag(false);
      setTimeout(() => grafo.zoomToFit(0, 40), 50);
    } else {
      let encajado = false;
      grafo.cooldownTime(5000).onEngineStop(() => {
        if (!encajado) grafo.zoomToFit(600, 40);
        encajado = true;
      });
    }

    const ajustar = () => grafo.width(lienzo.clientWidth).height(lienzo.clientHeight);
    ajustar();
    const ro = new ResizeObserver(ajustar);
    ro.observe(lienzo);
    const obs = alCambiarTema(() => {
      leerColores();
      grafo.linkColor(grafo.linkColor());
    });
    limpiezas.push(() => {
      ro.disconnect();
      obs.disconnect();
      grafo._destructor && grafo._destructor();
    });
  };

  const visor = (() => {
    let dialogo;
    let lienzo;
    let capa;
    let titulo;
    let descargar;
    let abrir;
    let estado = { x: 0, y: 0, k: 1 };
    let svg = null;
    const punteros = new Map();
    let pinza = null;

    const aplicar = () => {
      capa.style.transform = `translate(${estado.x}px, ${estado.y}px) scale(${estado.k})`;
    };

    const ajustarTema = () => {
      if (svg) svg.style.colorScheme = oscuro() ? "dark" : "light";
    };

    const encajar = () => {
      if (!svg) return;
      const ancho = parseFloat(svg.getAttribute("width")) || svg.viewBox.baseVal.width;
      const alto = parseFloat(svg.getAttribute("height")) || svg.viewBox.baseVal.height;
      const caja = lienzo.getBoundingClientRect();
      const k = Math.min((caja.width - 32) / ancho, (caja.height - 32) / alto);
      estado = { k, x: (caja.width - ancho * k) / 2, y: (caja.height - alto * k) / 2 };
      aplicar();
    };

    const zoom = (factor, cx, cy) => {
      const caja = lienzo.getBoundingClientRect();
      const px = cx === undefined ? caja.width / 2 : cx - caja.left;
      const py = cy === undefined ? caja.height / 2 : cy - caja.top;
      const k = Math.min(Math.max(estado.k * factor, 0.1), 12);
      estado.x = px - ((px - estado.x) * k) / estado.k;
      estado.y = py - ((py - estado.y) * k) / estado.k;
      estado.k = k;
      aplicar();
    };

    const boton = (texto, etiqueta, accion) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "l2m-visor__boton";
      b.textContent = texto;
      b.setAttribute("aria-label", etiqueta);
      b.title = etiqueta;
      b.addEventListener("click", accion);
      return b;
    };

    const crear = () => {
      dialogo = document.createElement("dialog");
      dialogo.className = "l2m-visor";
      dialogo.setAttribute("aria-label", "Visor de diagrama");
      const barra = document.createElement("div");
      barra.className = "l2m-visor__barra";
      titulo = document.createElement("p");
      titulo.className = "l2m-visor__titulo";
      const acciones = document.createElement("div");
      acciones.className = "l2m-visor__acciones";
      descargar = document.createElement("a");
      descargar.className = "l2m-visor__boton";
      descargar.textContent = "Descargar .drawio";
      descargar.setAttribute("download", "");
      abrir = document.createElement("a");
      abrir.className = "l2m-visor__boton";
      abrir.textContent = "Abrir en diagrams.net";
      abrir.target = "_blank";
      abrir.rel = "noopener";
      acciones.append(
        boton("−", "Alejar", () => zoom(1 / 1.25)),
        boton("+", "Acercar", () => zoom(1.25)),
        boton("Ajustar", "Ajustar a la pantalla", encajar),
        descargar,
        abrir,
        boton("Cerrar", "Cerrar el visor", () => dialogo.close()),
      );
      barra.append(titulo, acciones);
      lienzo = document.createElement("div");
      lienzo.className = "l2m-visor__lienzo";
      capa = document.createElement("div");
      capa.className = "l2m-visor__capa";
      lienzo.append(capa);
      const ayuda = document.createElement("p");
      ayuda.className = "l2m-visor__ayuda";
      ayuda.textContent = "Rueda o pellizco para zoom · arrastra para moverte · + − 0 en el teclado · Esc para cerrar";
      dialogo.append(barra, lienzo, ayuda);
      document.body.append(dialogo);

      lienzo.addEventListener("wheel", (e) => {
        e.preventDefault();
        zoom(Math.exp(-e.deltaY * (e.ctrlKey ? 0.01 : 0.0015)), e.clientX, e.clientY);
      }, { passive: false });
      lienzo.addEventListener("pointerdown", (e) => {
        lienzo.setPointerCapture(e.pointerId);
        punteros.set(e.pointerId, { x: e.clientX, y: e.clientY });
        if (punteros.size === 2) {
          const [a, b] = [...punteros.values()];
          pinza = Math.hypot(a.x - b.x, a.y - b.y);
        }
        lienzo.classList.add("l2m-visor__lienzo--arrastre");
      });
      lienzo.addEventListener("pointermove", (e) => {
        const previo = punteros.get(e.pointerId);
        if (!previo) return;
        const actual = { x: e.clientX, y: e.clientY };
        punteros.set(e.pointerId, actual);
        if (punteros.size === 2) {
          const [a, b] = [...punteros.values()];
          const distancia = Math.hypot(a.x - b.x, a.y - b.y);
          if (pinza) zoom(distancia / pinza, (a.x + b.x) / 2, (a.y + b.y) / 2);
          pinza = distancia;
        } else {
          estado.x += actual.x - previo.x;
          estado.y += actual.y - previo.y;
          aplicar();
        }
      });
      const soltar = (e) => {
        punteros.delete(e.pointerId);
        if (punteros.size < 2) pinza = null;
        if (!punteros.size) lienzo.classList.remove("l2m-visor__lienzo--arrastre");
      };
      lienzo.addEventListener("pointerup", soltar);
      lienzo.addEventListener("pointercancel", soltar);
      lienzo.addEventListener("dblclick", encajar);
      dialogo.addEventListener("keydown", (e) => {
        if (e.key === "+" || e.key === "=") zoom(1.25);
        else if (e.key === "-") zoom(1 / 1.25);
        else if (e.key === "0") encajar();
      });
      dialogo.addEventListener("close", () => {
        capa.replaceChildren();
        svg = null;
        document.documentElement.classList.remove("l2m-visor-abierto");
      });
      alCambiarTema(ajustarTema);
      window.addEventListener("resize", () => dialogo.open && encajar());
    };

    return async (img) => {
      if (!dialogo) crear();
      titulo.textContent = img.alt || "Diagrama";
      descargar.href = new URL(img.dataset.drawio, window.location.href).href;
      abrir.href = `https://app.diagrams.net/?url=${encodeURIComponent(img.dataset.drawioPublico)}`;
      capa.replaceChildren();
      document.documentElement.classList.add("l2m-visor-abierto");
      dialogo.showModal();
      try {
        const texto = await (await fetch(img.currentSrc || img.src)).text();
        const doc = new DOMParser().parseFromString(texto, "image/svg+xml");
        svg = document.importNode(doc.documentElement, true);
        svg.removeAttribute("content");
        svg.classList.add("l2m-visor__svg");
        capa.append(svg);
        ajustarTema();
        encajar();
      } catch (error) {
        const obj = document.createElement("img");
        obj.src = img.src;
        obj.alt = img.alt;
        capa.append(obj);
      }
    };
  })();

  const diagramas = () => {
    document.querySelectorAll(".md-typeset img[data-drawio]").forEach((img) => {
      if (img.dataset.visor) return;
      img.dataset.visor = "1";
      const disparador = img.closest("a") || img;
      disparador.classList.add("l2m-diagrama");
      disparador.setAttribute("aria-haspopup", "dialog");
      disparador.title = "Abrir en pantalla completa";
      disparador.addEventListener("click", (e) => {
        if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
        e.preventDefault();
        visor(img);
      });
    });
  };

  const swagger = async (el) => {
    if (el.dataset.listo) return;
    el.dataset.listo = "1";
    try {
      await Promise.all([cargar("vendor/swagger-ui/swagger-ui.css"), cargar("vendor/swagger-ui/swagger-ui-bundle.js")]);
    } catch (error) {
      return;
    }
    el.classList.add("l2m-swagger--activo");
    SwaggerUIBundle({
      url: new URL(el.dataset.spec, window.location.href).href,
      domNode: el,
      deepLinking: false,
      supportedSubmitMethods: [],
      defaultModelsExpandDepth: 0,
      docExpansion: "list",
      tryItOutEnabled: false,
      validatorUrl: null,
    });
  };

  const progreso = (() => {
    const NS = "http://www.w3.org/2000/svg";
    const DELPHI = new Set(["HashLoad/horse", "danieleteti/delphimvcframework"]);
    const numero = new Intl.NumberFormat("es", { maximumFractionDigits: 1 });
    const pct = (v) => `${numero.format(v)} %`;
    const instante = (x) => Date.parse(x.hora || x.fecha || 0);
    const ordenar = (lista) => (lista || []).map((x, i) => [x, i])
      .sort((a, b) => instante(a[0]) - instante(b[0]) || a[1] - b[1])
      .map(([x]) => x);
    const hay = (v) => v !== null && v !== undefined;

    const svg = (tag, attrs, padre) => {
      const el = document.createElementNS(NS, tag);
      Object.entries(attrs || {}).forEach(([k, v]) => el.setAttribute(k, v));
      if (padre) padre.append(el);
      return el;
    };
    const html = (tag, clase, texto, padre) => {
      const el = document.createElement(tag);
      if (clase) el.className = clase;
      if (texto !== undefined) el.textContent = texto;
      if (padre) padre.append(el);
      return el;
    };

    const escala = (max, partes) => {
      const bruto = max / partes;
      const base = 10 ** Math.floor(Math.log10(bruto));
      const paso = [1, 2, 2.5, 5, 10].map((f) => f * base).find((p) => p >= bruto);
      return { paso, tope: Math.ceil(max / paso) * paso };
    };

    const marco = ({ titulo, bajada, leyenda, columnas, filas }) => {
      const figura = html("figure", "l2m-grafica");
      const pie = html("figcaption", "l2m-grafica__cabecera", undefined, figura);
      html("p", "l2m-grafica__titulo", titulo, pie);
      html("p", "l2m-grafica__bajada", bajada, pie);
      if (leyenda) {
        const lista = html("ul", "l2m-grafica__leyenda", undefined, pie);
        leyenda.forEach(([nombre, clase]) => {
          const item = html("li", clase, undefined, lista);
          html("span", "l2m-grafica__muestra", undefined, item).setAttribute("aria-hidden", "true");
          item.append(nombre);
        });
      }
      const lienzo = html("div", "l2m-grafica__lienzo", undefined, figura);
      const globo = html("div", "l2m-grafica__globo", undefined, lienzo);
      globo.setAttribute("aria-live", "polite");
      globo.hidden = true;
      const tabla = html("details", "l2m-grafica__tabla", undefined, figura);
      html("summary", "", "Ver los datos", tabla);
      const t = html("table", "", undefined, tabla);
      const fila = html("tr", "", undefined, html("thead", "", undefined, t));
      columnas.forEach((c) => html("th", "", c, fila));
      const cuerpo = html("tbody", "", undefined, t);
      filas.forEach((f) => {
        const tr = html("tr", "", undefined, cuerpo);
        f.forEach((c) => html("td", "", c, tr));
      });
      const mostrar = (cabeza, datos, x, y) => {
        globo.replaceChildren();
        html("strong", "", cabeza, globo);
        datos.forEach(([nombre, valor, clase]) => {
          const l = html("span", `l2m-grafica__dato ${clase || ""}`, undefined, globo);
          html("i", clase ? "l2m-grafica__muestra" : "l2m-grafica__muestra l2m-grafica__muestra--vacia", undefined, l);
          html("span", "", nombre, l);
          html("b", "", valor, l);
        });
        globo.hidden = false;
        const ancho = lienzo.clientWidth;
        const caja = globo.getBoundingClientRect();
        globo.style.left = `${Math.min(Math.max(x - caja.width / 2, 0), ancho - caja.width)}px`;
        globo.style.top = `${Math.max(y - caja.height - 14, 0)}px`;
      };
      const ocultar = () => { globo.hidden = true; };
      return { figura, lienzo, mostrar, ocultar };
    };

    const plano = (g, alto, margen, etiqueta) => {
      g.lienzo.querySelector("svg")?.remove();
      const ancho = Math.max(g.lienzo.clientWidth, 280);
      const raiz = svg("svg", { width: ancho, height: alto, viewBox: `0 0 ${ancho} ${alto}`, role: "group", "aria-label": etiqueta, class: "l2m-grafica__svg" });
      g.lienzo.prepend(raiz);
      raiz.addEventListener("pointerleave", g.ocultar);
      return { raiz, ancho, x0: margen.izquierda, x1: ancho - margen.derecha, y0: alto - margen.abajo, y1: margen.arriba };
    };

    const ejeY = (p, tope, paso, formato) => {
      const y = (v) => p.y0 - (v / tope) * (p.y0 - p.y1);
      for (let v = 0; v <= tope + 1e-9; v += paso) {
        svg("line", { x1: p.x0, x2: p.x1, y1: y(v), y2: y(v), class: v === 0 ? "l2m-grafica__base" : "l2m-grafica__rejilla" }, p.raiz);
        svg("text", { x: p.x0 - 8, y: y(v), class: "l2m-grafica__eje", "text-anchor": "end", "dominant-baseline": "middle" }, p.raiz).textContent = formato(v);
      }
      return y;
    };

    const ejeX = (p, cx, etiquetas) => {
      etiquetas.forEach(([principal, secundaria], i) => {
        const t = svg("text", { x: cx(i), y: p.y0 + 17, class: "l2m-grafica__eje", "text-anchor": "middle" }, p.raiz);
        svg("tspan", { x: cx(i) }, t).textContent = principal;
        if (secundaria) svg("tspan", { x: cx(i), dy: 13, class: "l2m-grafica__eje--tenue" }, t).textContent = secundaria;
      });
    };

    const partir = (version) => {
      const m = String(version).match(/^([\d.]+)(.*)$/);
      return m ? [m[1], m[2]] : [String(version), ""];
    };

    const zona = (p, x, ancho, etiqueta, alEntrar) => {
      const r = svg("rect", { x: x - ancho / 2, y: p.y1 - 16, width: ancho, height: p.y0 - p.y1 + 16, class: "l2m-grafica__zona", tabindex: 0, role: "img", "aria-label": etiqueta }, p.raiz);
      r.addEventListener("pointerenter", alEntrar);
      r.addEventListener("focus", alEntrar);
      return r;
    };

    const equivalencia = (datos) => {
      const puntos = ordenar(datos.equivalenciaArchivos).map((e, i) => ({ ...e, paso: i + 1, valor: (100 * e.equivalentes) / e.total }));
      const g = marco({
        titulo: "Archivos equivalentes por paso",
        bajada: "Casos del arnés diferencial cuya salida coincide con la del original. Encima de cada columna, equivalentes sobre total.",
        leyenda: [["Todos equivalentes", "l2m-ok"], ["Con diferencias", "l2m-aviso"]],
        columnas: ["Paso", "Motor", "Equivalentes", "%"],
        filas: puntos.map((e) => [String(e.paso), e.motor, `${e.equivalentes}/${e.total}`, pct(e.valor)]),
      });
      g.dibujar = () => {
        const p = plano(g, 250, { arriba: 26, derecha: 8, abajo: 44, izquierda: 44 }, `Equivalencia de archivos en ${puntos.length} pasos`);
        const y = ejeY(p, 100, 25, (v) => `${v} %`);
        const banda = (p.x1 - p.x0) / puntos.length;
        const cx = (i) => p.x0 + banda * (i + 0.5);
        const grosor = Math.min(24, banda * 0.55);
        const conValor = banda >= 40;
        puntos.forEach((e, i) => {
          const clase = e.equivalentes === e.total ? "l2m-ok" : "l2m-aviso";
          const cima = y(e.valor);
          const r = Math.min(4, p.y0 - cima, grosor / 2);
          const x = cx(i) - grosor / 2;
          svg("path", {
            class: `l2m-grafica__barra ${clase}`,
            d: `M${x},${p.y0}V${cima + r}Q${x},${cima} ${x + r},${cima}H${x + grosor - r}Q${x + grosor},${cima} ${x + grosor},${cima + r}V${p.y0}Z`,
          }, p.raiz);
          if (conValor) {
            svg("text", { x: cx(i), y: cima - 8, class: "l2m-grafica__valor", "text-anchor": "middle" }, p.raiz).textContent = `${e.equivalentes}/${e.total}`;
          }
        });
        ejeX(p, cx, puntos.map((e) => partir(e.motor)));
        puntos.forEach((e, i) => {
          zona(p, cx(i), banda, `Paso ${e.paso}, motor ${e.motor}: ${e.equivalentes} de ${e.total} equivalentes`, () => g.mostrar(`Paso ${e.paso} · ${e.motor}`, [
            ["Equivalentes", `${e.equivalentes}/${e.total}`, e.equivalentes === e.total ? "l2m-ok" : "l2m-aviso"],
            ["Porcentaje", pct(e.valor)],
          ], cx(i), y(e.valor)));
        });
      };
      return g;
    };

    const lineas = (g, { alto, xs, series, tope, paso, formato, etiqueta, cabeza, extra }) => {
      const p = plano(g, alto, { arriba: 18, derecha: 12, abajo: 44, izquierda: 44 }, etiqueta);
      const y = (v) => p.y0 - (v / tope) * (p.y0 - p.y1);
      const finales = series.map((s) => {
        const i = s.valores.map(hay).lastIndexOf(true);
        return { s, i, v: s.valores[i], y: y(s.valores[i]) };
      });
      const ordenadas = [...finales].sort((a, b) => a.y - b.y);
      const separadas = p.x1 - p.x0 > 360 && ordenadas.every((f, k) => k === 0 || f.y - ordenadas[k - 1].y >= 15);
      if (separadas) p.x1 -= 96;
      ejeY(p, tope, paso, formato);
      const banda = (p.x1 - p.x0) / xs.length;
      const cx = (i) => p.x0 + banda * (i + 0.5);
      const guia = svg("line", { y1: p.y1, y2: p.y0, class: "l2m-grafica__guia", visibility: "hidden" }, p.raiz);
      series.forEach((s) => {
        let d = "";
        let abierto = false;
        s.valores.forEach((v, i) => {
          if (!hay(v)) { abierto = false; return; }
          d += `${abierto ? "L" : "M"}${cx(i)},${y(v)}`;
          abierto = true;
        });
        svg("path", { d, class: `l2m-grafica__linea ${s.clase}` }, p.raiz);
      });
      const marcas = [];
      series.forEach((s) => s.valores.forEach((v, i) => {
        if (hay(v)) marcas.push([i, svg("circle", { cx: cx(i), cy: y(v), r: 4, class: `l2m-grafica__punto ${s.clase}` }, p.raiz)]);
      }));
      if (separadas) {
        finales.forEach((f) => {
          svg("text", { x: cx(f.i) + 10, y: f.y, class: "l2m-grafica__valor", "dominant-baseline": "middle" }, p.raiz).textContent = `${f.s.nombre} ${formato(f.v)}`;
        });
      }
      ejeX(p, cx, xs.map((x) => x.etiqueta));
      const apagar = () => {
        guia.setAttribute("visibility", "hidden");
        marcas.forEach(([, c]) => c.classList.remove("l2m-grafica__punto--activo"));
      };
      xs.forEach((x, i) => {
        const valores = series.map((s) => s.valores[i]).filter(hay);
        const cima = valores.length ? y(Math.max(...valores)) : p.y0;
        const r = zona(p, cx(i), banda, x.resumen, () => {
          guia.setAttribute("x1", cx(i));
          guia.setAttribute("x2", cx(i));
          guia.setAttribute("visibility", "visible");
          marcas.forEach(([j, c]) => c.classList.toggle("l2m-grafica__punto--activo", j === i));
          const filas = series.map((s) => [s.nombre, hay(s.valores[i]) ? formato(s.valores[i]) : "sin dato", s.clase]);
          g.mostrar(cabeza(x), filas.concat(extra ? extra(x) : []), cx(i), cima);
        });
        r.addEventListener("blur", () => { apagar(); g.ocultar(); });
      });
      p.raiz.addEventListener("pointerleave", apagar);
    };

    const pruebas = (datos) => {
      const pasos = ordenar(datos.equivalenciaArchivos);
      const corridas = ordenar(datos.pruebas).map((c, i) => {
        const vigente = pasos.filter((e) => instante(e) <= instante(c)).pop();
        return { ...c, n: i + 1, motor: vigente ? vigente.motor : "previa", total: (c.java || 0) + (c.rust || 0) + (c.angular || 0) };
      });
      const series = [
        { nombre: "Java", clase: "l2m-s1", valores: corridas.map((c) => c.java) },
        { nombre: "Rust", clase: "l2m-s2", valores: corridas.map((c) => c.rust) },
        { nombre: "Angular", clase: "l2m-s3", valores: corridas.map((c) => c.angular) },
      ];
      const texto = (v) => (hay(v) ? String(v) : "—");
      const g = marco({
        titulo: "Pruebas por suite",
        bajada: "Pruebas en cada corrida: API en Java, worker en Rust y front en Angular. Bajo cada corrida, la versión del motor vigente.",
        leyenda: series.map((s) => [s.nombre, s.clase]),
        columnas: ["Corrida", "Motor", "Java", "Rust", "Angular", "Total"],
        filas: corridas.map((c) => [String(c.n), c.motor, texto(c.java), texto(c.rust), texto(c.angular), String(c.total)]),
      });
      const { paso, tope } = escala(Math.max(...corridas.flatMap((c) => [c.java || 0, c.rust || 0, c.angular || 0])), 4);
      g.dibujar = () => lineas(g, {
        alto: 260,
        xs: corridas.map((c) => ({ ...c, etiqueta: [`#${c.n}`, c.motor], resumen: `Corrida ${c.n}, motor ${c.motor}: Java ${texto(c.java)}, Rust ${texto(c.rust)}, Angular ${texto(c.angular)}` })),
        series,
        tope,
        paso,
        formato: (v) => numero.format(v),
        etiqueta: `Pruebas por suite en ${corridas.length} corridas`,
        cabeza: (c) => `Corrida ${c.n} · ${c.motor}`,
        extra: (c) => [["Total", String(c.total)]],
      });
      return g;
    };

    const corpus = (datos) => {
      const ponderado = (repos) => {
        const archivos = repos.reduce((s, r) => s + r.archivos, 0);
        return archivos ? repos.reduce((s, r) => s + r.archivos * r.okPct, 0) / archivos : null;
      };
      const medidas = ordenar(datos.corpus).map((c) => ({
        ...c,
        cobol: ponderado(c.repos.filter((r) => !DELPHI.has(r.repo))),
        delphi: ponderado(c.repos.filter((r) => DELPHI.has(r.repo))),
      }));
      const series = [
        { nombre: "COBOL", clase: "l2m-s1", valores: medidas.map((m) => m.cobol) },
        { nombre: "Delphi", clase: "l2m-s2", valores: medidas.map((m) => m.delphi) },
      ];
      const g = marco({
        titulo: "Corpus real: archivos ok",
        bajada: "Archivos reconocidos y traducidos sin error en repositorios públicos, ponderado por el tamaño de cada repositorio.",
        leyenda: series.map((s) => [s.nombre, s.clase]),
        columnas: ["Motor", "COBOL", "Delphi", "Proyectos ok"],
        filas: medidas.map((m) => [m.motor, pct(m.cobol), pct(m.delphi), `${m.proyectosOk}/${m.proyectosTotal}`]),
      });
      g.dibujar = () => lineas(g, {
        alto: 250,
        xs: medidas.map((m) => ({ ...m, etiqueta: partir(m.motor), resumen: `Motor ${m.motor}: COBOL ${pct(m.cobol)}, Delphi ${pct(m.delphi)}` })),
        series,
        tope: 100,
        paso: 25,
        formato: pct,
        etiqueta: `Archivos ok del corpus en ${medidas.length} versiones del motor`,
        cabeza: (m) => `Motor ${m.motor}`,
        extra: (m) => [["Proyectos ok", `${m.proyectosOk}/${m.proyectosTotal}`]],
      });
      return g;
    };

    return async (el) => {
      if (el.dataset.listo) return;
      el.dataset.listo = "1";
      let datos;
      try {
        const respuesta = await fetch(new URL(el.dataset.src, window.location.href));
        datos = await respuesta.json();
      } catch (error) {
        return;
      }
      const graficas = [equivalencia, pruebas, corpus].map((f) => f(datos));
      el.classList.add("l2m-progreso--activo");
      el.replaceChildren(...graficas.map((g) => g.figura));
      let ancho = 0;
      let cuadro = 0;
      const dibujar = () => {
        if (el.clientWidth === ancho) return;
        ancho = el.clientWidth;
        graficas.forEach((g) => {
          g.ocultar();
          g.dibujar();
        });
      };
      dibujar();
      const ro = new ResizeObserver(() => {
        cancelAnimationFrame(cuadro);
        cuadro = requestAnimationFrame(dibujar);
      });
      ro.observe(el);
      limpiezas.push(() => {
        cancelAnimationFrame(cuadro);
        ro.disconnect();
      });
    };
  })();

  const iniciar = () => {
    limpiar();
    document.querySelectorAll(".l2m-universo").forEach(universo);
    document.querySelectorAll(".l2m-swagger[data-spec]").forEach(swagger);
    document.querySelectorAll(".l2m-progreso[data-src]").forEach(progreso);
    diagramas();
  };

  if (window.document$ && typeof window.document$.subscribe === "function") {
    window.document$.subscribe(iniciar);
  } else {
    document.addEventListener("DOMContentLoaded", iniciar);
  }
})();
