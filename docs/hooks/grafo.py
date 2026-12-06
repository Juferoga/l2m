import json
import os
import posixpath
import re
from html import escape
from urllib.parse import urldefrag, urljoin, urlsplit

from mkdocs.structure.nav import Section
from mkdocs.structure.pages import Page

GENERAL = "General"
FUERA = "Fuera del menú"

HREF = re.compile(r'<a\b[^>]*?\bhref="([^"]+)"', re.I)
IMAGEN_SVG = re.compile(r'<img\b([^>]*?)\bsrc="([^"]+\.svg)"([^>]*?)\s*/?>', re.I)

estado = {"nav": None, "paginas": {}, "enlaces": {}}


def on_nav(nav, config, files):
    estado["nav"] = nav
    estado["paginas"] = {}
    estado["enlaces"] = {}
    return nav


def paginas_de(seccion):
    for hijo in seccion.children:
        if isinstance(hijo, Section):
            yield from paginas_de(hijo)
        elif isinstance(hijo, Page):
            yield hijo


def secciones(nav):
    orden = [GENERAL]
    de_pagina = {}
    for item in nav.items:
        if isinstance(item, Section):
            orden.append(item.title)
            for pagina in paginas_de(item):
                de_pagina[pagina.file.src_uri] = item.title
        elif isinstance(item, Page):
            de_pagina[item.file.src_uri] = GENERAL
    return orden, de_pagina


def normalizar(url):
    ruta = posixpath.normpath(url)
    return ruta if ruta.endswith("/") or "." in posixpath.basename(ruta) else ruta + "/"


def on_page_content(html, page, config, files):
    base = "/" + page.url
    destinos = set()
    for href in HREF.findall(html):
        if href.startswith(("#", "mailto:", "tel:")) or urlsplit(href).scheme:
            continue
        destinos.add(normalizar(urldefrag(urljoin(base, href)).url))
    estado["paginas"][page.file.src_uri] = page
    estado["enlaces"][page.file.src_uri] = destinos
    return marcar_diagramas(html, page, config, files)


def marcar_diagramas(html, page, config, files):
    site = (config.get("site_url") or "").rstrip("/") + "/"
    base = "/" + page.url

    def reemplazo(m):
        antes, src, despues = m.group(1), m.group(2), m.group(3)
        if "data-drawio" in antes + despues:
            return m.group(0)
        svg = urljoin(base, src).lstrip("/")
        fuente = files.get_file_from_path(posixpath.splitext(svg)[0] + ".drawio")
        if fuente is None:
            return m.group(0)
        relativo = posixpath.relpath("/" + fuente.url, posixpath.dirname(base))
        return (
            f'<img{antes}src="{src}"{despues} data-drawio="{escape(relativo)}"'
            f' data-drawio-publico="{escape(urljoin(site, fuente.url))}">'
        )

    return IMAGEN_SVG.sub(reemplazo, html)


def on_post_build(config):
    nav = estado["nav"]
    if nav is None:
        return
    orden, de_pagina = secciones(nav)
    por_url = {}
    nodos = []
    for src, page in sorted(estado["paginas"].items()):
        seccion = de_pagina.get(src, FUERA)
        if seccion not in orden:
            orden.append(seccion)
        por_url[normalizar("/" + page.url) if page.url else "/"] = src
        nodos.append({"id": src, "titulo": page.title or src, "url": page.url, "seccion": orden.index(seccion)})
    aristas = set()
    for src, destinos in estado["enlaces"].items():
        for destino in destinos:
            otro = por_url.get(destino)
            if otro and otro != src:
                aristas.add(tuple(sorted((src, otro))))
    grado = dict.fromkeys(por_url.values(), 0)
    for a, b in aristas:
        grado[a] += 1
        grado[b] += 1
    for nodo in nodos:
        nodo["grado"] = grado[nodo["id"]]
    datos = {
        "secciones": orden,
        "nodos": nodos,
        "aristas": [{"source": a, "target": b} for a, b in sorted(aristas)],
    }
    destino = os.path.join(config["site_dir"], "assets", "graph.json")
    os.makedirs(os.path.dirname(destino), exist_ok=True)
    with open(destino, "w", encoding="utf-8") as salida:
        json.dump(datos, salida, ensure_ascii=False, separators=(",", ":"))
