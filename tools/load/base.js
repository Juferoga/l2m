import http from 'k6/http';
import { sleep } from 'k6';
import { BASE, STATS, resp5xx } from './lib.js';

export const options = {
  summaryTrendStats: STATS,
  vus: 1,
  duration: __ENV.DURACION || '30s',
  thresholds: {
    l2m_5xx: ['rate==0'],
    http_req_failed: ['rate<0.01'],
    http_req_duration: ['p(95)<500'],
  },
};

export default function () {
  const res = http.get(`${BASE}/health`, { tags: { name: 'GET /health' } });
  resp5xx.add(res.status >= 500);
  sleep(0.1);
}
