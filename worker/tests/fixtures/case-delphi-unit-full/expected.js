const logger = console;

const ROJO = 0;
const VERDE = 1;
const AZUL = 2;

let calls = 0;

export function clamp(value, low, high) {
  let result = 0;
  calls++;
  if (value < low) {
    result = low;
  } else if (value > high) {
    result = high;
  } else {
    result = value;
  }
  return result;
}

export function show(color) {
  if (color === ROJO) {
    logger.info("rojo");
  } else if (color === VERDE) {
    logger.info("verde");
  } else {
    logger.info("otro");
  }
}

function helper() {
  return calls * 2;
}

export function initialize() {
  calls = 0;
}
