import { pathToFileURL } from "node:url";

const logger = console;

let wsNombre = "ANA       ";
let wsApellido = "RUIZ      ";
let wsSalida = "                    ";
let wsCsv = "uno,dos     ";
let wsP1 = "      ";
let wsP2 = "      ";
let l2mTexto = "";
let l2mPosicion = 0;
let l2mLargo = 0;
let l2mDesborde = false;
let l2mResto = "";

export function main() {
  l2mTexto = "";
  l2mDesborde = false;
  l2mPosicion = wsNombre.indexOf(" ") + 1;
  if (l2mPosicion > 0) {
    l2mTexto += wsNombre.slice(0, l2mPosicion - 1);
  } else {
    l2mTexto += wsNombre;
  }
  l2mTexto += "-";
  l2mPosicion = wsApellido.indexOf(" ") + 1;
  if (l2mPosicion > 0) {
    l2mTexto += wsApellido.slice(0, l2mPosicion - 1);
  } else {
    l2mTexto += wsApellido;
  }
  l2mLargo = l2mTexto.length;
  if (l2mLargo > 20) {
    l2mLargo = 20;
    l2mDesborde = true;
  }
  wsSalida = l2mTexto.slice(0, l2mLargo) + wsSalida.slice(l2mLargo, l2mLargo + (20 - l2mLargo));
  if (l2mDesborde) {
    logger.info("DESBORDE");
  }
  l2mResto = wsCsv;
  if (l2mResto.length > 0) {
    l2mPosicion = l2mResto.indexOf(",") + 1;
    if (l2mPosicion > 0) {
      wsP1 = l2mResto.slice(0, l2mPosicion - 1).slice(0, 6).padEnd(6);
      l2mResto = l2mResto.slice(l2mPosicion, l2mPosicion + (l2mResto.length - (l2mPosicion + 1) + 1));
    } else {
      wsP1 = l2mResto.slice(0, 6).padEnd(6);
      l2mResto = "";
    }
  }
  if (l2mResto.length > 0) {
    l2mPosicion = l2mResto.indexOf(",") + 1;
    if (l2mPosicion > 0) {
      wsP2 = l2mResto.slice(0, l2mPosicion - 1).slice(0, 6).padEnd(6);
      l2mResto = l2mResto.slice(l2mPosicion, l2mPosicion + (l2mResto.length - (l2mPosicion + 1) + 1));
    } else {
      wsP2 = l2mResto.slice(0, 6).padEnd(6);
      l2mResto = "";
    }
  }
  logger.info(`${wsSalida}|${wsP1}|${wsP2}`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
