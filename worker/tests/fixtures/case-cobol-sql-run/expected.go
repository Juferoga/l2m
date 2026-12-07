package main

import (
	"database/sql"
	"errors"
	"fmt"
	"log"
	"math/big"
	"strconv"
	"strings"
)

var wsId = 1001
var wsNombre = "            "
var wsSaldo int64 = 0
var wsNota = "it's */ ${x} \\u000a \"q\" "
var wsInd = 0
var wsFilas = 0
var sqlcode = 0

var db *sql.DB
var sqlResult sqlOutcome
var sqlCursors = map[string]*sql.Rows{}

func UseDB(conn *sql.DB) {
	db = conn
}

func main() {
	log.SetFlags(0)
	sqlResult = sqlQuery("SELECT NOMBRE, SALDO FROM CUENTAS WHERE ID = ?", 2, wsId)
	sqlcode = sqlResult.code
	if sqlResult.code == 0 {
		wsNombre = sqlText(sqlResult.row[0], 12)
		if sqlResult.row[1] == nil {
			wsInd = -1
		} else {
			wsInd = 0
			wsSaldo = sqlScaled(sqlResult.row[1], 2)
		}
	}
	log.Printf("SELECT %s %s|%s %s", fmtPic(big.NewInt(int64(sqlcode)), 9, 0, true), wsNombre, fmtPic(big.NewInt(wsSaldo), 7, 2, true), fmtPic(big.NewInt(int64(wsInd)), 4, 0, true))
	sqlResult = sqlQuery("SELECT NOTA FROM CUENTAS WHERE ID = ?", 1, wsId)
	sqlcode = sqlResult.code
	if sqlResult.code == 0 {
		if sqlResult.row[0] == nil {
			wsInd = -1
		} else {
			wsInd = 0
			wsNota = sqlText(sqlResult.row[0], 24)
		}
	}
	log.Printf("NOTA %s %s %s", fmtPic(big.NewInt(int64(sqlcode)), 9, 0, true), fmtPic(big.NewInt(int64(wsInd)), 4, 0, true), wsNota)
	wsSaldo = fitPic(decAdd(big.NewInt(wsSaldo), big.NewInt(100_25)), 9, true)
	sqlResult = sqlUpdate("UPDATE CUENTAS SET SALDO = ?, NOTA = ? WHERE ID = ? AND NOMBRE <> 'O''Brien */ ${y} \\u000a \"z\"'", formatScaled(big.NewInt(wsSaldo), 2), wsNota, wsId)
	sqlcode = sqlResult.code
	log.Printf("UPDATE %s", fmtPic(big.NewInt(int64(sqlcode)), 9, 0, true))
	sqlResult = sqlUpdate("INSERT INTO MOVIMIENTOS (CUENTA, MONTO, NOTA) VALUES (?, ?, 'abono')", wsId, formatScaled(big.NewInt(wsSaldo), 2))
	sqlcode = sqlResult.code
	log.Printf("INSERT %s", fmtPic(big.NewInt(int64(sqlcode)), 9, 0, true))
	sqlResult = sqlUpdate("DELETE FROM PENDIENTES WHERE CUENTA = ?", wsId)
	sqlcode = sqlResult.code
	log.Printf("DELETE %s", fmtPic(big.NewInt(int64(sqlcode)), 9, 0, true))
	wsId = 9999
	sqlResult = sqlQuery("SELECT NOMBRE FROM CUENTAS WHERE ID = ?", 1, wsId)
	sqlcode = sqlResult.code
	if sqlResult.code == 0 {
		wsNombre = sqlText(sqlResult.row[0], 12)
	}
	if sqlcode == 100 {
		log.Printf("NO ENCONTRADO %s %s", fmtPic(big.NewInt(int64(wsId)), 6, 0, false), wsNombre)
	}
	sqlResult = sqlOpen("C1", "SELECT ID, SALDO FROM CUENTAS WHERE SALDO > ? ORDER BY ID", formatScaled(big.NewInt(wsSaldo), 2))
	sqlcode = sqlResult.code
	for sqlcode == 0 {
		sqlResult = sqlFetch("C1", 2)
		sqlcode = sqlResult.code
		if sqlResult.code == 0 {
			wsId = sqlInt(sqlResult.row[0])
			wsSaldo = sqlScaled(sqlResult.row[1], 2)
		}
		if sqlcode == 0 {
			wsFilas = fitInt(wsFilas+1, 3, false)
			log.Printf("FILA %s %s", fmtPic(big.NewInt(int64(wsId)), 6, 0, false), fmtPic(big.NewInt(wsSaldo), 7, 2, true))
		}
	}
	log.Printf("FIN CURSOR %s", fmtPic(big.NewInt(int64(sqlcode)), 9, 0, true))
	sqlResult = sqlClose("C1")
	sqlcode = sqlResult.code
	sqlResult = sqlCommand("COMMIT")
	sqlcode = sqlResult.code
	log.Printf("FILAS %s %s", fmtPic(big.NewInt(int64(wsFilas)), 3, 0, false), fmtPic(big.NewInt(int64(sqlcode)), 9, 0, true))
}

func decAdd(left, right *big.Int) *big.Int {
	return new(big.Int).Add(left, right)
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

func fitInt(value, width int, signed bool) int {
	limit := 1
	for range width {
		limit *= 10
	}
	kept := value % limit
	if kept < 0 && !signed {
		kept = -kept
	}
	return kept
}

func formatScaled(value *big.Int, scale int) string {
	sign := ""
	if value.Sign() < 0 {
		sign = "-"
	}
	text := new(big.Int).Abs(value).String()
	if len(text) < scale+1 {
		text = strings.Repeat("0", scale+1-len(text)) + text
	}
	if scale == 0 {
		return sign + text
	}
	return sign + text[:len(text)-scale] + "." + text[len(text)-scale:]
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

func sqlOpen(name, query string, args ...any) sqlOutcome {
	if db == nil {
		return sqlFailure(errors.New("sin conexión: llame a UseDB"))
	}
	rows, err := db.Query(query, args...)
	if err != nil {
		return sqlFailure(err)
	}
	if previous, found := sqlCursors[name]; found {
		previous.Close()
	}
	sqlCursors[name] = rows
	return sqlOutcome{0, "00000", nil}
}

func sqlFetch(name string, columns int) sqlOutcome {
	rows, found := sqlCursors[name]
	if !found {
		return sqlOutcome{-501, "24501", nil}
	}
	if !rows.Next() {
		if err := rows.Err(); err != nil {
			return sqlFailure(err)
		}
		return sqlOutcome{100, "02000", nil}
	}
	row := make([]any, columns)
	targets := make([]any, columns)
	for column := range row {
		targets[column] = &row[column]
	}
	if err := rows.Scan(targets...); err != nil {
		return sqlFailure(err)
	}
	return sqlOutcome{0, "00000", row}
}

func sqlClose(name string) sqlOutcome {
	rows, found := sqlCursors[name]
	if !found {
		return sqlOutcome{-501, "24501", nil}
	}
	delete(sqlCursors, name)
	if err := rows.Close(); err != nil {
		return sqlFailure(err)
	}
	return sqlOutcome{0, "00000", nil}
}
