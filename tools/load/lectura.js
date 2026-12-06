import http from 'k6/http';
import { check } from 'k6';
import { BASE, STATS, resp5xx } from './lib.js';

export const options = {
  summaryTrendStats: STATS,
  scenarios: {
    lectura: {
      executor: 'ramping-vus',
      startVUs: 1,
      stages: [
        { duration: __ENV.RAMPA || '60s', target: 50 },
        { duration: __ENV.MESETA || '60s', target: 50 },
        { duration: '10s', target: 0 },
      ],
      gracefulRampDown: '10s',
    },
  },
  thresholds: {
    l2m_5xx: ['rate==0'],
    http_req_failed: ['rate<0.001'],
    http_reqs: ['rate>30'],
    http_req_duration: ['p(95)<2500'],
    'http_req_duration{name:GET /api/rules}': ['p(95)<2500'],
    'http_req_duration{name:GET /api/migrations}': ['p(95)<2500'],
  },
};

export default function () {
  const reglas = http.get(`${BASE}/api/rules`, { tags: { name: 'GET /api/rules' } });
  resp5xx.add(reglas.status >= 500);
  check(reglas, { 'reglas 200': (r) => r.status === 200 });
  const lista = http.get(`${BASE}/api/migrations?limit=20`, { tags: { name: 'GET /api/migrations' } });
  resp5xx.add(lista.status >= 500);
  check(lista, { 'lista 200': (r) => r.status === 200 });
}
