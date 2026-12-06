import { check } from 'k6';
import { STATS, RUN, aDone, crear, detalle, esperar, programa } from './lib.js';

export const options = {
  summaryTrendStats: STATS,
  scenarios: {
    caliente: {
      executor: 'constant-vus',
      vus: Number(__ENV.VUS || 20),
      duration: __ENV.DURACION || '60s',
    },
  },
  thresholds: {
    l2m_5xx: ['rate==0'],
    http_req_failed: ['rate<0.001'],
    http_reqs: ['rate>150'],
    'http_req_duration{name:POST /api/migrations}': ['p(95)<400'],
    l2m_a_done_ms: ['p(95)<450'],
  },
};

const CODIGO = programa(`caliente${RUN}`);

export function setup() {
  const res = crear(CODIGO, 'calienta');
  const id = res.json('id');
  const estado = esperar('/api/migrations', id, 'GET /api/migrations/{id}', 30000, 0.1);
  if (estado !== 'done') {
    throw new Error(`no se pudo calentar la cache: ${estado}`);
  }
}

export default function () {
  const inicio = Date.now();
  const res = crear(CODIGO, 'caliente');
  const ok = check(res, { 'POST 202': (r) => r.status === 202 });
  if (!ok) {
    return;
  }
  const id = res.json('id');
  let estado = res.json('status');
  if (estado !== 'done') {
    estado = esperar('/api/migrations', id, 'GET /api/migrations/{id}', 30000, 0.05);
  }
  aDone.add(Date.now() - inicio);
  const lectura = detalle('/api/migrations', id, 'GET /api/migrations/{id}');
  check(lectura, { 'detalle done': (r) => r.status === 200 && r.json('status') === 'done' });
}
