package main

import (
	"log"
	"math/big"
	"strings"
)

var wsId = 1
var wsSql = "                                                                                "
var sqlcode = 0

func main() {
	log.SetFlags(0)
	// TODO(legacy2modern): COBOL-EXEC-SQL (linea 8) EXEC SQL WHENEVER SQLERROR GO TO FALLO END-EXEC
	// TODO(legacy2modern): COBOL-EXEC-SQL (linea 9)
	//   EXEC SQL
	//       PREPARE S1 FROM :WS-SQL
	//   END-EXEC
	// TODO(legacy2modern): COBOL-EXEC-SQL (linea 12)
	//   EXEC SQL
	//       SELECT A.ID, '* / ${x} /u000a ? fin'
	//         FROM CUENTAS A
	//        WHERE A.ID = 1
	//          AND A.NOTA = 'sin INTO: queda como TODO'
	//   END-EXEC
	// TODO(legacy2modern): COBOL-EXEC-SQL (linea 18)
	//   EXEC SQL
	//       SELECT
	//           COLUMNA_01,
	//           COLUMNA_02,
	//           COLUMNA_03,
	//           COLUMNA_04,
	//           COLUMNA_05,
	//           COLUMNA_06,
	//           COLUMNA_07,
	//           COLUMNA_08,
	//           COLUMNA_09,
	//           COLUMNA_10,
	//           COLUMNA_11,
	//           COLUMNA_12,
	//           COLUMNA_13,
	//           COLUMNA_14,
	//           COLUMNA_15,
	//           COLUMNA_16,
	//           COLUMNA_17,
	//           COLUMNA_18,
	//           COLUMNA_19,
	//           COLUMNA_20,
	//           COLUMNA_21,
	//           COLUMNA_22,
	//           COLUMNA_23,
	//           COLUMNA_24,
	//           COLUMNA_25,
	//           COLUMNA_26,
	//           COLUMNA_27,
	//           COLUMNA_28,
	//           COLUMNA_29,
	//           COLUMNA_30,
	//           COLUMNA_31,
	//           COLUMNA_32,
	//           COLUMNA_33,
	//           COLUMNA_34,
	//           COLUMNA_35,
	//           COLUMNA_36,
	//           COLUMNA_37,
	//           COLUMNA_38,
	//   ... (16 lineas mas, ver fuente linea 18)
	log.Printf("%s", fmtPic(big.NewInt(int64(wsId)), 6, 0, false))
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
