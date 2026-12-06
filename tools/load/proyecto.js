import http from 'k6/http';
import { check, sleep } from 'k6';
import { Counter } from 'k6/metrics';
import { BASE, RUN, STATS, extremo, esperar, llave, multipart, registrar, resp5xx } from './lib.js';

const ocupado = new Counter('l2m_busy_503');
const DESTINOS = ['java', 'node', 'python', 'go', 'rust'];

export const options = {
  summaryTrendStats: STATS,
  scenarios: {
    proyecto: {
      executor: 'constant-vus',
      vus: Number(__ENV.VUS || 4),
      duration: __ENV.DURACION || '60s',
      gracefulStop: '60s',
    },
  },
  thresholds: {
    l2m_5xx: ['rate==0'],
    l2m_jobs_failed: ['count==0'],
    l2m_jobs_timeout: ['count==0'],
    l2m_jobs_done: ['rate>10'],
    l2m_e2e_ms: ['p(99)<1000'],
  },
};

http.setResponseCallback(http.expectedStatuses(200, 202, 503));

export default function () {
  const inicio = Date.now();
  const form = multipart({
    sourceLanguage: 'cobol',
    targetLanguage: DESTINOS[__ITER % DESTINOS.length],
    sampleId: 'cooperativa-cobol',
    projectName: `carga-${RUN}-${__VU}-${__ITER}`,
  });
  const res = http.post(`${BASE}/api/projects`, form.cuerpo, {
    headers: { 'Content-Type': form.tipo, 'Idempotency-Key': llave('proyecto') },
    tags: { name: 'POST /api/projects' },
  });
  resp5xx.add(res.status >= 500 && res.status !== 503);
  if (res.status === 503) {
    ocupado.add(1);
    sleep(Number(res.headers['Retry-After'] || 1));
    return;
  }
  const ok = check(res, { 'POST 202': (r) => r.status === 202 });
  if (!ok) {
    return;
  }
  let estado = res.json('status');
  if (estado !== 'done') {
    estado = esperar('/api/projects', res.json('id'), 'GET /api/projects/{id}', 40000, 0.1);
  }
  extremo.add(Date.now() - inicio);
  registrar(estado);
}
