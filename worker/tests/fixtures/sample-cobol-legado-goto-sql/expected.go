package main

import (
	"database/sql"
	"errors"
	"fmt"
	"log"
	"math/big"
	"os"
	"strconv"
	"strings"
)

// TODO(legacy2modern): COBOL-REDEFINES (linea 15) 01 WS-BALANCE-TEXT REDEFINES WS-BALANCE PIC X(11).
// TODO(legacy2modern): COBOL-COPY (linea 12) COPY PARAMETROS.
// TODO(legacy2modern): COBOL-FILE-IO (linea 9) FD CLIENTES.

var regCliente = "                                                                                "
var wsAccountId = 12345678
var wsBalance int64 = 0
var wsMonthTotal [12]int64
var wsIndex = 1
var wsStatus = "00"
var sqlcode = 0

var db *sql.DB
var sqlResult sqlOutcome

func UseDB(conn *sql.DB) {
	db = conn
}

func mainLogic() {
	// TODO(legacy2modern): COBOL-FILE-IO (linea 22) OPEN INPUT CLIENTES
	sqlResult = sqlQuery("SELECT SALDO FROM CUENTAS WHERE ID = ?", 1, wsAccountId)
	sqlcode = sqlResult.code
	if sqlResult.code == 0 {
		wsBalance = sqlScaled(sqlResult.row[0], 2)
	}
	if big.NewInt(wsBalance).Cmp(big.NewInt(0)) < 0 {
		// TODO(legacy2modern): COBOL-GOTO (linea 28) GO TO ERROR-EXIT
		//   sin el salto, el flujo sigue de largo; revisar si corresponde return o break
	}
	wsMonthTotal[wsIndex-1] = fitPic(big.NewInt(wsBalance), 9, false)
	log.Printf("SALDO CUENTA %s: %s", fmtPic(big.NewInt(int64(wsAccountId)), 8, 0, false), fmtPic(big.NewInt(wsBalance), 9, 2, true))
	// TODO(legacy2modern): COBOL-FILE-IO (linea 32) CLOSE CLIENTES
}

func errorExit() {
	log.Printf("SALDO NEGATIVO EN CUENTA %s", fmtPic(big.NewInt(int64(wsAccountId)), 8, 0, false))
	wsStatus = "99"
	os.Exit(0)
}

func main() {
	log.SetFlags(0)
	mainLogic()
}

func pow10(exponent int64) *big.Int {
	return new(big.Int).Exp(big.NewInt(10), big.NewInt(exponent), nil)
}

func narrow(value *big.Int) int64 {
	if !value.IsInt64() {
		panic("desbordamiento decimal: el valor no cabe en int64")
	}
	return value.Int64()
}

func fitPic(value *big.Int, width int64, signed bool) int64 {
	kept := new(big.Int).Rem(new(big.Int).Abs(value), pow10(width))
	if signed && value.Sign() < 0 {
		kept.Neg(kept)
	}
	return narrow(kept)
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

type sqlOutcome struct {
	code  int
	state string
	row   []any
}

func sqlQuery(query string, columns int, args ...any) sqlOutcome {
	if db == nil {
		return sqlFailure(errors.New("sin conexión: llame a UseDB"))
	}
	row := make([]any, columns)
	targets := make([]any, columns)
	for column := range row {
		targets[column] = &row[column]
	}
	err := db.QueryRow(query, args...).Scan(targets...)
	if errors.Is(err, sql.ErrNoRows) {
		return sqlOutcome{100, "02000", nil}
	}
	if err != nil {
		return sqlFailure(err)
	}
	return sqlOutcome{0, "00000", row}
}

func sqlUpdate(query string, args ...any) sqlOutcome {
	if db == nil {
		return sqlFailure(errors.New("sin conexión: llame a UseDB"))
	}
	result, err := db.Exec(query, args...)
	if err != nil {
		return sqlFailure(err)
	}
	if count, err := result.RowsAffected(); err == nil && count == 0 {
		return sqlOutcome{100, "02000", nil}
	}
	return sqlOutcome{0, "00000", nil}
}

func sqlCommand(query string) sqlOutcome {
	if db == nil {
		return sqlFailure(errors.New("sin conexión: llame a UseDB"))
	}
	if _, err := db.Exec(query); err != nil {
		return sqlFailure(err)
	}
	return sqlOutcome{0, "00000", nil}
}

func sqlFailure(err error) sqlOutcome {
	log.Printf("Error SQL: %v", err)
	return sqlOutcome{-1, "HY000", nil}
}

func sqlString(value any) string {
	switch typed := value.(type) {
	case nil:
		return ""
	case []byte:
		return string(typed)
	case string:
		return typed
	case float64:
		return strconv.FormatFloat(typed, 'f', -1, 64)
	default:
		return fmt.Sprint(typed)
	}
}

func sqlScaled(value any, scale int) int64 {
	text := strings.TrimSpace(sqlString(value))
	negative := strings.HasPrefix(text, "-")
	text = strings.TrimLeft(text, "+-")
	whole, fraction, _ := strings.Cut(text, ".")
	if len(fraction) < scale {
		fraction += strings.Repeat("0", scale-len(fraction))
	}
	digits := whole + fraction[:scale]
	if digits == "" {
		return 0
	}
	scaled, err := strconv.ParseInt(digits, 10, 64)
	if err != nil {
		panic("valor decimal inválido: " + text)
	}
	if negative {
		return -scaled
	}
	return scaled
}

func sqlInt(value any) int {
	return int(sqlScaled(value, 0))
}

func sqlText(value any, width int) string {
	runes := []rune(sqlString(value))
	if width == 0 {
		return string(runes)
	}
	if len(runes) >= width {
		return string(runes[:width])
	}
	return string(runes) + strings.Repeat(" ", width-len(runes))
}
