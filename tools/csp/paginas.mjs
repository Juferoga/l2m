import { readFileSync } from 'node:fs';
import { chromium, firefox, webkit } from 'playwright';

const BASES = (process.env.BASES || 'http://127.0.0.1:34180').split(',');
const NAVEGADORES = (process.env.NAVEGADORES || 'chromium,firefox,webkit').split(',');
const MOTORES = { chromium, firefox, webkit };
const FIJAS = ['/', '/ingresar', '/privacidad', '/migrar', '/migrar/proyecto', '/historial', '/historial/proyectos', '/reglas', '/metricas', '/admin/usuarios'];
const CONTADOR = `window.goatcounter = { count(vars) {
  navigator.sendBeacon('https://legacy2modern.goatcounter.com/count?p=' + encodeURIComponent(vars.path));
  new Image().src = 'https://legacy2modern.goatcounter.com/count?i=' + encodeURIComponent(vars.path);
} };`;
const CODIGO = readFileSync(new URL('../load/fixtures/programa.cbl', import.meta.url), 'utf8').replace('@@N@@', `csp${Date.now()}`);

async function esperarFin(contexto, url) {
  for (let i = 0; i < 100; i++) {
    const res = await contexto.request.get(url);
    const estado = (await res.json()).status;
    if (estado === 'done' || estado === 'failed') return estado;
    await new Promise((r) => setTimeout(r, 300));
  }
  throw new Error(`sin terminar: ${url}`);
}

async function datos(contexto, base) {
  const job = await contexto.request.post(`${base}/api/migrations`, {
    data: { sourceLanguage: 'cobol', targetLanguage: 'java', code: CODIGO, fileName: 'CSP.cbl' },
    headers: { 'Idempotency-Key': `csp-job-${Date.now()}` },
  });
  const jobId = (await job.json()).id;
  const proyecto = await contexto.request.post(`${base}/api/projects`, {
    multipart: { sourceLanguage: 'cobol', targetLanguage: 'java', sampleId: 'cooperativa-cobol', projectName: 'csp' },
    headers: { 'Idempotency-Key': `csp-proyecto-${Date.now()}` },
  });
  const proyectoId = (await proyecto.json()).id;
  await esperarFin(contexto, `${base}/api/migrations/${jobId}`);
  await esperarFin(contexto, `${base}/api/projects/${proyectoId}`);
  return [`/historial/${jobId}`, `/historial/proyectos/${proyectoId}`];
}

async function revisar(motor, base) {
  const navegador = await MOTORES[motor].launch();
  const contexto = await navegador.newContext({ ignoreHTTPSErrors: true });
  await contexto.route('https://gc.zgo.at/**', (route) => route.fulfill({ contentType: 'text/javascript', body: CONTADOR }));
  await contexto.route('https://legacy2modern.goatcounter.com/**', (route) => route.fulfill({ status: 204 }));
  await contexto.addInitScript(() => {
    window.__csp = [];
    document.addEventListener('securitypolicyviolation', (e) => window.__csp.push(`${e.effectiveDirective} ${e.blockedURI} ${e.sourceFile}:${e.lineNumber}`));
  });
  const rutas = [...FIJAS, ...(await datos(contexto, base))];
  const fallas = [];
  for (const ruta of rutas) {
    const pagina = await contexto.newPage();
    const consola = [];
    pagina.on('console', (m) => {
      if (/content.security.policy|csp/i.test(m.text())) consola.push(m.text());
    });
    pagina.on('pageerror', (e) => consola.push(`pageerror: ${e.message}`));
    const res = await pagina.goto(`${base}${ruta}`, { waitUntil: 'load' });
    await pagina.waitForLoadState('networkidle', { timeout: 10000 }).catch(() => undefined);
    await pagina.waitForTimeout(1500);
    const politica = res.headers()['content-security-policy'] ?? '';
    const nonce = /'nonce-([0-9a-f]{32})'/.exec(politica)?.[1];
    const estilos = await pagina.evaluate(() => [...document.querySelectorAll('style')].map((s) => s.nonce));
    const violaciones = [...(await pagina.evaluate(() => window.__csp)), ...consola];
    const problemas = [];
    if (!nonce) problemas.push('sin nonce en la cabecera');
    if (/script-src[^;]*'unsafe-inline'/.test(politica)) problemas.push("script-src con 'unsafe-inline'");
    if (estilos.some((n) => n !== nonce)) problemas.push(`estilos sin el nonce: ${estilos.filter((n) => n !== nonce).length}`);
    problemas.push(...violaciones);
    console.log(`${motor} ${base}${ruta} -> ${res.status()} ${pagina.url().replace(base, '')} estilos=${estilos.length} ${problemas.length ? 'FALLA' : 'ok'}`);
    for (const p of problemas) console.log(`    ${p}`);
    if (problemas.length) fallas.push(ruta);
    await pagina.close();
  }
  await navegador.close();
  return fallas.length;
}

let total = 0;
for (const base of BASES) for (const motor of NAVEGADORES) total += await revisar(motor, base);
console.log(total ? `${total} páginas con problemas` : 'sin violaciones de CSP');
process.exit(total ? 1 : 0);
