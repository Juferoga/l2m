const logger = console;

const BASE_FEE = 15000;

export function monthlyPayment(principal, months) {
  let result = 0n;
  if (months <= 0) {
    return 0n;
  }
  result = roundDiv(principal * 10n ** 38n / BigInt(months) + 15000n * 10n ** 42n, 10n ** 38n);
  return result;
}

export function isEligible(score) {
  return score >= 650 && score <= 850;
}

function roundDiv(value, divisor) {
  const half = divisor / 2n;
  return (value < 0n ? value - half : value + half) / divisor;
}
