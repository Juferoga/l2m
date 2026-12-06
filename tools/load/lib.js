import http from 'k6/http';
import { sleep } from 'k6';
import { Counter, Rate, Trend } from 'k6/metrics';

export const BASE = __ENV.BASE_URL || 'http://127.0.0.1:28080';
export const RUN = __ENV.RUN_ID || '0';
export const STATS = ['avg', 'min', 'med', 'p(90)', 'p(95)', 'p(99)', 'max'];

export const resp5xx = new Rate('l2m_5xx');
export const jobsDone = new Counter('l2m_jobs_done');
export const jobsFailed = new Counter('l2m_jobs_failed');
export const jobsTimeout = new Counter('l2m_jobs_timeout');
export const aDone = new Trend('l2m_a_done_ms', true);
export const extremo = new Trend('l2m_e2e_ms', true);

const PLANTILLA = open('./fixtures/programa.cbl');

export function programa(literal) {
  return PLANTILLA.replace('@@N@@', literal);
}

function iteracion() {
  return typeof __ITER === 'undefined' ? 0 : __ITER;
}

export function literalUnico() {
  return `${RUN}${__VU}x${iteracion()}`;
}

export function llave(prefijo) {
  return `${prefijo}-${RUN}-${__VU}-${iteracion()}`;
}

export function crear(codigo, etiqueta) {
  const cuerpo = JSON.stringify({
    sourceLanguage: 'cobol',
    targetLanguage: 'java',
    code: codigo,
    fileName: 'CARGA.cbl',
  });
  const res = http.post(`${BASE}/api/migrations`, cuerpo, {
    headers: { 'Content-Type': 'application/json', 'Idempotency-Key': llave(etiqueta) },
    tags: { name: 'POST /api/migrations' },
  });
  resp5xx.add(res.status >= 500);
  return res;
}

export function detalle(ruta, id, etiqueta) {
  const res = http.get(`${BASE}${ruta}/${id}`, { tags: { name: etiqueta } });
  resp5xx.add(res.status >= 500);
  return res;
}

export function esperar(ruta, id, etiqueta, limiteMs, pausaS) {
  const desde = Date.now();
  while (Date.now() - desde < limiteMs) {
    const res = detalle(ruta, id, etiqueta);
    if (res.status === 200) {
      const estado = res.json('status');
      if (estado === 'done' || estado === 'failed') {
        return estado;
      }
    }
    sleep(pausaS);
  }
  return 'timeout';
}

export function registrar(estado) {
  if (estado === 'done') {
    jobsDone.add(1);
  } else if (estado === 'failed') {
    jobsFailed.add(1);
  } else {
    jobsTimeout.add(1);
  }
}

export function multipart(campos) {
  const borde = `----l2m${RUN}${__VU}${__ITER}`;
  const cuerpo = Object.keys(campos)
    .map((k) => `--${borde}\r\nContent-Disposition: form-data; name="${k}"\r\n\r\n${campos[k]}\r\n`)
    .join('') + `--${borde}--\r\n`;
  return { cuerpo, tipo: `multipart/form-data; boundary=${borde}` };
}
