package main

import (
	"log"
	"math/big"
	"strings"
)

// TODO(legacy2modern): COBOL-UNKNOWN (linea 6) 01 WS-ENORME PIC X(70000).
// TODO(legacy2modern): COBOL-OCCURS (linea 8) 05 WS-FILA PIC 9(4) OCCURS 999999999.

var wsLargo = "ABC                                                                                                 "
var wsItem [10]int

func mainPara() {
	// TODO(legacy2modern): COBOL-UNKNOWN (linea 13) MOVE "XYZ" TO WS-ENORME
	// TODO(legacy2modern): COBOL-OCCURS (linea 14) MOVE 1 TO WS-FILA ( 1 )
	wsItem[0] = 2
	log.Printf("[%s]", wsLargo)
	log.Printf("%s", fmtPic(big.NewInt(int64(wsItem[0])), 4, 0, false))
}

func main() {
	log.SetFlags(0)
	mainPara()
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
