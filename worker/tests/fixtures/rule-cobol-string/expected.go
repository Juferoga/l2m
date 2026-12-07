package main

import (
	"fmt"
	"log"
	"strings"
)

var wsNombre = "ANA       "
var wsApellido = "RUIZ      "
var wsSalida = "                    "
var wsCsv = "uno,dos     "
var wsP1 = "      "
var wsP2 = "      "
var l2mTexto = ""
var l2mPosicion = 0
var l2mLargo = 0
var l2mDesborde = false
var l2mResto = ""

func main() {
	log.SetFlags(0)
	l2mTexto = ""
	l2mDesborde = false
	l2mPosicion = strings.Index(wsNombre, " ") + 1
	if l2mPosicion > 0 {
		l2mTexto += wsNombre[0:l2mPosicion - 1]
	} else {
		l2mTexto += wsNombre
	}
	l2mTexto += "-"
	l2mPosicion = strings.Index(wsApellido, " ") + 1
	if l2mPosicion > 0 {
		l2mTexto += wsApellido[0:l2mPosicion - 1]
	} else {
		l2mTexto += wsApellido
	}
	l2mLargo = len(l2mTexto)
	if l2mLargo > 20 {
		l2mLargo = 20
		l2mDesborde = true
	}
	wsSalida = l2mTexto[0:l2mLargo] + wsSalida[l2mLargo:l2mLargo + (20 - l2mLargo)]
	if l2mDesborde {
		log.Println("DESBORDE")
	}
	l2mResto = wsCsv
	if len(l2mResto) > 0 {
		l2mPosicion = strings.Index(l2mResto, ",") + 1
		if l2mPosicion > 0 {
			wsP1 = fmt.Sprintf("%-6.6s", l2mResto[0:l2mPosicion - 1])
			l2mResto = l2mResto[l2mPosicion:l2mPosicion + (len(l2mResto) - (l2mPosicion + 1) + 1)]
		} else {
			wsP1 = fmt.Sprintf("%-6.6s", l2mResto)
			l2mResto = ""
		}
	}
	if len(l2mResto) > 0 {
		l2mPosicion = strings.Index(l2mResto, ",") + 1
		if l2mPosicion > 0 {
			wsP2 = fmt.Sprintf("%-6.6s", l2mResto[0:l2mPosicion - 1])
			l2mResto = l2mResto[l2mPosicion:l2mPosicion + (len(l2mResto) - (l2mPosicion + 1) + 1)]
		} else {
			wsP2 = fmt.Sprintf("%-6.6s", l2mResto)
			l2mResto = ""
		}
	}
	log.Printf("%s|%s|%s", wsSalida, wsP1, wsP2)
}
