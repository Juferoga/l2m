package main

import (
	"fmt"
	"log"
	"math/big"
	"strings"
)

// TODO(legacy2modern): COBOL-OCCURS (linea 8) 10 WS-CELL PIC 9(4) OCCURS 4 TIMES.

var wsN = 3
var wsValue [10]int
var wsText = "ABC       "
var wsOut = "                    "
var l2mTexto = ""
var l2mPosicion = 0
var l2mLargo = 0

func main() {
	log.SetFlags(0)
	// TODO(legacy2modern): COBOL-OCCURS (linea 14) MOVE 1 TO WS-CELL ( 1 2 )
	wsValue[1] = 7
	// TODO(legacy2modern): COBOL-UNKNOWN (linea 16) ACCEPT WS-TEXT
	l2mTexto = ""
	l2mPosicion = strings.Index(wsText, " ") + 1
	if l2mPosicion > 0 {
		l2mTexto += wsText[0:l2mPosicion - 1]
	} else {
		l2mTexto += wsText
	}
	l2mLargo = len(l2mTexto)
	if l2mLargo > 20 {
		l2mLargo = 20
	}
	wsOut = l2mTexto[0:l2mLargo] + wsOut[l2mLargo:l2mLargo + (20 - l2mLargo)]
	wsOut = fmt.Sprintf("%-20.20s", wsText[0:2])
	log.Printf("%s %s", strings.ToUpper(wsText), fmtPic(big.NewInt(int64(wsValue[1])), 4, 0, false))
}

func fmtPic(value *big.Int, digits, scale int, signed bool) string {
	sign := "+"
	if value.Sign() < 0 {
		sign = "-"
	}
	width := digits + scale
	text := new(big.Int).Abs(value).String()
	if len(text) < width {
		text = strings.Repeat("0", width-len(text)) + text
	}
	text = text[len(text)-width:]
	if scale > 0 {
		text = text[:digits] + "." + text[digits:]
	}
	if signed {
		return sign + text
	}
	return text
}
