import { pathToFileURL } from "node:url";

const logger = console;

let a = 999;
let b = 0;
let c = 0n;
let d = 0n;
let n = 12345;

export function main() {
  a = Number(fitPic(BigInt(a + 1), 3));
  logger.info(`A ${fmtPic(a, 3, 0)}`);
  a = Number(fitPic(1005n, 3));
  logger.info(`A ${fmtPic(a, 3, 0)}`);
  a = Number(fitPic(-7n, 3));
  logger.info(`A ${fmtPic(a, 3, 0)}`);
  b = Number(fitPic(-1234n, 3, true));
  logger.info(`B ${fmtPic(b, 3, 0, true)}`);
  c = fitPic(12345_67n, 5);
  logger.info(`C ${fmtPic(c, 3, 2)}`);
  c = fitPic(12345_68n, 5);
  logger.info(`C ${fmtPic(c, 3, 2)}`);
  d = fitPic(roundDiv(0n - 99999_995n, 10n), 5, true);
  logger.info(`D ${fmtPic(d, 3, 2, true)}`);
  a = Number(fitPic(BigInt(n), 3));
  logger.info(`A ${fmtPic(a, 3, 0)}`);
  a = Number(fitPic(-5n, 3));
  logger.info(`A ${fmtPic(a, 3, 0)}`);
  a = 7;
  if (1000 + a < 1000 && 1000 + a > -1000) {
    a = Number(fitPic(BigInt(1000 + a), 3));
    logger.info(`OK ${fmtPic(a, 3, 0)}`);
  } else {
    logger.info(`SIZE ERROR ${fmtPic(a, 3, 0)}`);
  }
  if (1 + a < 1000 && 1 + a > -1000) {
    a = Number(fitPic(BigInt(1 + a), 3));
    logger.info(`OK ${fmtPic(a, 3, 0)}`);
  } else {
    logger.info(`SIZE ERROR ${fmtPic(a, 3, 0)}`);
  }
  if (a + 995 < 1000 && a + 995 > -1000) {
    a = Number(fitPic(BigInt(a + 995), 3));
  } else {
    logger.info(`SIZE ERROR ${fmtPic(a, 3, 0)}`);
  }
  if (999_995n < 999_995n && 999_995n > -999_995n) {
    c = fitPic(1000_00n, 5);
  } else {
    logger.info(`SIZE ERROR C ${fmtPic(c, 3, 2)}`);
  }
  if (999_995n < 1000_000n && 999_995n > -1000_000n) {
    c = fitPic(999_99n, 5);
    logger.info(`OK C ${fmtPic(c, 3, 2)}`);
  } else {
    logger.info(`SIZE ERROR C ${fmtPic(c, 3, 2)}`);
  }
  if (-5 < 1000 && -5 > -1000) {
    a = Number(fitPic(-5n, 3));
    logger.info(`OK NEG ${fmtPic(a, 3, 0)}`);
  } else {
    logger.info(`SIZE ERROR NEG ${fmtPic(a, 3, 0)}`);
  }
  logger.info(`DIV0 ${fmtPic(a, 3, 0)}`);
}

function fitPic(value, width, signed = false) {
  const limit = 10n ** BigInt(width);
  const kept = value % limit;
  return signed || kept >= 0n ? kept : -kept;
}

function roundDiv(value, divisor) {
  const half = divisor / 2n;
  return (value < 0n ? value - half : value + half) / divisor;
}

function fmtPic(value, digits, scale, signed = false) {
  const scaled = BigInt(value);
  const width = digits + scale;
  let text = (scaled < 0n ? -scaled : scaled).toString().padStart(width, "0").slice(-width);
  if (scale > 0) {
    text = `${text.slice(0, digits)}.${text.slice(digits)}`;
  }
  if (!signed) {
    return text;
  }
  return (scaled < 0n ? "-" : "+") + text;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
