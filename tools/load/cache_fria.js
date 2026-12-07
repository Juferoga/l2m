import { check } from 'k6';
import { STATS, crear, esperar, extremo, literalUnico, programa, registrar } from './lib.js';

export const options = {
  summaryTrendStats: STATS,
  scenarios: {
    fria: {
      executor: 'constant-vus',
      vus: Number(__ENV.VUS || 24),
      duration: __ENV.DURACION || '60s',
      gracefulStop: '60s',
    },
  },
  thresholds: {
    l2m_5xx: ['rate==0'],
    l2m_jobs_failed: ['count==0'],
    l2m_jobs_timeout: ['count==0'],
    http_req_failed: ['rate<0.001'],
    l2m_jobs_done: ['rate>40'],
    l2m_e2e_ms: [`p(99)<${__ENV.UMBRAL_E2E_P99 || 1500}`],
  },
};

export default function () {
  const inicio = Date.now();
  const res = crear(programa(literalUnico()), 'fria');
  const ok = check(res, { 'POST 202': (r) => r.status === 202 });
  if (!ok) {
    return;
  }
  let estado = res.json('status');
  if (estado !== 'done') {
    estado = esperar('/api/migrations', res.json('id'), 'GET /api/migrations/{id}', 30000, 0.05);
  }
  extremo.add(Date.now() - inicio);
  registrar(estado);
}
