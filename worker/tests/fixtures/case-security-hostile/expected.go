package main

import (
	"log"
	"math/big"
	"strings"
)

var wsA = "a\\\\u000a`${x}{}%s'\u202e\u2066z         "
var wsN = 5

func main() {
	log.SetFlags(0)
	log.Printf("HOLA {} %s", fmtPic(big.NewInt(int64(wsN)), 3, 0, false))
	log.Printf("q\\\\u000a`${x}{y}%%s'\u2028\u0001%s %s", fmtPic(big.NewInt(int64(wsN)), 3, 0, false), wsA)
	log.Printf("fin\\%s", fmtPic(big.NewInt(int64(wsN)), 3, 0, false))
	// TODO(legacy2modern): COBOL-EXEC-SQL (linea 11) EXEC SQL SELECT "/u000aSystem.out.println("PWNED");//" END-EXEC
	// TODO(legacy2modern): COBOL-EXEC-SQL (linea 12) EXEC SQL SELECT "* / ? /u000d PWNED" END-EXEC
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
