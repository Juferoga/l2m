import http from 'k6/http';
import { check, sleep } from 'k6';
import { Counter } from 'k6/metrics';
import { BASE, RUN, STATS, programa, resp5xx } from './lib.js';

const aceptadas = new Counter('l2m_status_202');
const limitadas = new Counter('l2m_status_429');
const errores5xx = new Counter('l2m_status_5xx');
const sostenidas202 = new Counter('l2m_sostenido_202');
const sostenidas429 = new Counter('l2m_sostenido_429');

export const options = {
  summaryTrendStats: STATS,
  scenarios: {
    limite: {
      executor: 'per-vu-iterations',
      vus: 1,
      iterations: 1,
      maxDuration: '3m',
    },
  },
  thresholds: {
    l2m_5xx: ['rate==0'],
    l2m_status_5xx: ['count==0'],
    l2m_status_429: ['count>0'],
    l2m_sostenido_202: ['count>=5', 'count<=14'],
    checks: ['rate==1'],
  },
};

http.setResponseCallback(http.expectedStatuses(202, 429));

const BASES = (__ENV.BASES || BASE).split(',');
let turno = 0;

function enviar(cuerpo, llaveFija) {
  const replica = turno++ % BASES.length;
  const res = http.post(`${BASES[replica]}/api/migrations`, cuerpo, {
    headers: { 'Content-Type': 'application/json', 'Idempotency-Key': llaveFija },
    tags: { name: 'POST /api/migrations', replica: String(replica) },
  });
  resp5xx.add(res.status >= 500);
  if (res.status === 202) {
    aceptadas.add(1);
  } else if (res.status === 429) {
    limitadas.add(1);
  } else if (res.status >= 500) {
    errores5xx.add(1);
  }
  return res;
}

export default function () {
  const total = Number(__ENV.PETICIONES || 45);
  const cuerpo = JSON.stringify({
    sourceLanguage: 'cobol',
    targetLanguage: 'java',
    code: programa(`limite${RUN}`),
    fileName: 'CARGA.cbl',
  });
  const llaveFija = `limite-${RUN}`;
  let espera = 0;
  for (let i = 0; i < total; i++) {
    const res = enviar(cuerpo, llaveFija);
    if (res.status === 429) {
      const retry = Number(res.headers['Retry-After']);
      check(res, {
        '429 con Retry-After': () => Number.isInteger(retry) && retry >= 1,
        '429 con cuerpo rate_limited': (r) => r.json('error') === 'rate_limited',
      });
      espera = retry;
    } else {
      check(res, { 'no es 5xx': (r) => r.status === 202 });
    }
  }
  if (espera > 0) {
    sleep(Math.min(espera, 65) + 1);
    const res = enviar(cuerpo, llaveFija);
    check(res, { 'recupera 202 tras Retry-After': (r) => r.status === 202 });
  }
  const segundos = Number(__ENV.SOSTENIDO || 20);
  for (let i = 0; i < segundos; i++) {
    const res = enviar(cuerpo, llaveFija);
    if (res.status === 202) {
      sostenidas202.add(1);
    } else if (res.status === 429) {
      sostenidas429.add(1);
    }
    sleep(1);
  }
}
