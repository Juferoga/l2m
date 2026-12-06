import http from 'k6/http';
import { check } from 'k6';
import { sleep } from 'k6';
import { BASE, programa, resp5xx } from './lib.js';

const DELPHI = open('./fixtures/impuestos.pas');
const DESTINOS = ['java', 'node', 'python', 'go', 'rust'];
const IDENTIDAD = __ENV.USUARIO ? { 'Remote-User': __ENV.USUARIO } : {};

export const options = {
  scenarios: {
    sintetico: {
      executor: 'constant-arrival-rate',
      rate: Number(__ENV.POR_MINUTO || 3),
      timeUnit: '1m',
      duration: __ENV.DURACION || '72h',
      preAllocatedVUs: 2,
      maxVUs: 4,
    },
  },
  summaryTrendStats: ['avg', 'p(95)', 'max'],
};

function elegir(lista) {
  return lista[Math.floor(Math.random() * lista.length)];
}

export default function () {
  const delphi = Math.random() < 0.3;
  const repetido = Math.random() < 0.25;
  const literal = repetido ? 'demo' : `${Date.now()}${__VU}`;
  const cuerpo = JSON.stringify({
    sourceLanguage: delphi ? 'delphi' : 'cobol',
    targetLanguage: elegir(DESTINOS),
    code: delphi ? DELPHI : programa(literal),
    fileName: delphi ? 'IMPUESTOS.pas' : 'SINTETICO.cbl',
  });
  const res = http.post(`${BASE}/api/migrations`, cuerpo, {
    headers: { ...IDENTIDAD, 'Content-Type': 'application/json', 'Idempotency-Key': `sint-${Date.now()}-${__VU}-${__ITER}` },
    tags: { name: 'POST /api/migrations' },
  });
  resp5xx.add(res.status >= 500);
  if (check(res, { 'POST 202': (r) => r.status === 202 }) && res.json('status') !== 'done') {
    const id = res.json('id');
    for (let i = 0; i < 60; i++) {
      const d = http.get(`${BASE}/api/migrations/${id}`, { headers: IDENTIDAD, tags: { name: 'GET /api/migrations/{id}' } });
      resp5xx.add(d.status >= 500);
      if (d.status !== 200 || ['done', 'failed'].includes(d.json('status'))) {
        break;
      }
      sleep(0.5);
    }
  }
  if (Math.random() < 0.5) {
    resp5xx.add(http.get(`${BASE}/api/migrations?limit=20`, { headers: IDENTIDAD, tags: { name: 'GET /api/migrations' } }).status >= 500);
  }
  if (Math.random() < 0.2) {
    resp5xx.add(http.get(`${BASE}/api/rules`, { headers: IDENTIDAD, tags: { name: 'GET /api/rules' } }).status >= 500);
  }
}
