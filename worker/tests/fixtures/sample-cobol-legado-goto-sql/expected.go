package main

import (
	"bufio"
	"database/sql"
	"errors"
	"fmt"
	"io"
	"log"
	"math/big"
	"os"
	"strconv"
	"strings"
)

// TODO(legacy2modern): COBOL-REDEFINES (linea 15) 01 WS-BALANCE-TEXT REDEFINES WS-BALANCE PIC X(11).
// TODO(legacy2modern): COBOL-COPY (linea 12) COPY PARAMETROS.

var regCliente = "                                                                                "
var wsAccountId = 12345678
var wsBalance int64 = 0
var wsMonthTotal [12]int64
var wsIndex = 1
var wsStatus = "00"
var sqlcode = 0
var clientesEstado = "00"

var db *sql.DB
var sqlResult sqlOutcome

func UseDB(conn *sql.DB) {
	db = conn
}

func mainLogic() {
	clientesEstado = fileOpen("CLIENTES", "CLIENTES.DAT", "I", false, true, 80)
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
	clientesEstado = fileClose("CLIENTES", true)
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

type cobFile struct {
	mode    string
	width   int
	handle  *os.File
	reader  *bufio.Reader
	rest    *string
	record  string
	ended   bool
	pending bool
}

var cobFiles = map[string]*cobFile{}

func filePath(assigned string) string {
	path := strings.TrimSpace(assigned)
	if !strings.ContainsAny(path, "/\\") {
		key := []byte(path)
		for at, ch := range key {
			if !(ch >= 'A' && ch <= 'Z' || ch >= 'a' && ch <= 'z' || ch >= '0' && ch <= '9' || ch == '_') {
				key[at] = '_'
			}
		}
		for _, variable := range []string{"DD_" + string(key), "dd_" + string(key)} {
			if value := os.Getenv(variable); value != "" {
				return value
			}
		}
	}
	return path
}

func fileStatus(name, status string, strict bool) string {
	if strict && status[0] >= '1' {
		reasons := map[string]string{
			"10": "end of file",
			"35": "file does not exist",
			"37": "permission denied",
			"41": "file already open",
			"42": "file not open",
			"46": "read after end of file",
			"47": "input denied",
			"48": "output denied",
		}
		reason, found := reasons[status]
		if !found {
			reason = "permanent error"
		}
		fmt.Fprintf(os.Stderr, "libcob: error: %s (status = %s) for file %s\n", reason, status, name)
		os.Exit(1)
	}
	return status
}

func fileFailure(name string, err error, strict bool) string {
	if errors.Is(err, os.ErrPermission) {
		return fileStatus(name, "37", strict)
	}
	return fileStatus(name, "30", strict)
}

func fileOpen(name, assigned, mode string, optional, strict bool, fixedWidth int) string {
	if _, open := cobFiles[name]; open {
		return fileStatus(name, "41", strict)
	}
	path := filePath(assigned)
	info, statErr := os.Stat(path)
	exists := statErr == nil
	if mode == "I" {
		if !exists {
			if !optional {
				return fileStatus(name, "35", strict)
			}
			cobFiles[name] = &cobFile{mode: mode, width: fixedWidth}
			return "05"
		}
		if info.IsDir() {
			return fileStatus(name, "37", strict)
		}
		handle, err := os.Open(path)
		if err != nil {
			return fileFailure(name, err, strict)
		}
		cobFiles[name] = &cobFile{mode: mode, width: fixedWidth, handle: handle, reader: bufio.NewReader(handle)}
		return "00"
	}
	status := "00"
	flags := os.O_WRONLY | os.O_CREATE | os.O_TRUNC
	if mode == "E" {
		flags = os.O_WRONLY | os.O_CREATE | os.O_APPEND
		if !exists {
			if !optional {
				return fileStatus(name, "35", strict)
			}
			status = "05"
		}
	}
	if exists && info.IsDir() {
		return fileStatus(name, "37", strict)
	}
	handle, err := os.OpenFile(path, flags, 0o644)
	if err != nil {
		return fileFailure(name, err, strict)
	}
	cobFiles[name] = &cobFile{mode: mode, width: fixedWidth, handle: handle}
	return status
}

func fileClose(name string, strict bool) string {
	file, open := cobFiles[name]
	if !open {
		return fileStatus(name, "42", strict)
	}
	delete(cobFiles, name)
	if file.handle == nil {
		return "00"
	}
	if file.pending {
		if _, err := file.handle.WriteString("\n"); err != nil {
			return fileStatus(name, "30", strict)
		}
	}
	if err := file.handle.Close(); err != nil {
		return fileStatus(name, "30", strict)
	}
	return "00"
}

func fileRead(name string, width int, strict, atEnd bool) string {
	file, open := cobFiles[name]
	if !open || file.mode != "I" {
		return fileStatus(name, "47", strict)
	}
	if file.ended {
		return fileStatus(name, "46", strict)
	}
	if file.width > 0 {
		data := make([]byte, width)
		copy(data, file.record)
		n := 0
		if file.reader != nil {
			var err error
			n, err = io.ReadFull(file.reader, data)
			if err != nil && err != io.EOF && err != io.ErrUnexpectedEOF {
				return fileStatus(name, "30", strict)
			}
		}
		if n == 0 {
			file.ended = true
			if atEnd {
				return "10"
			}
			return fileStatus(name, "10", strict)
		}
		file.record = string(data)
		return "00"
	}
	var line string
	if file.rest != nil {
		line = *file.rest
		file.rest = nil
	} else {
		text := ""
		var err error
		if file.reader != nil {
			text, err = file.reader.ReadString('\n')
		}
		if text == "" {
			if err != nil && !errors.Is(err, io.EOF) {
				return fileStatus(name, "30", strict)
			}
			file.ended = true
			if atEnd {
				return "10"
			}
			return fileStatus(name, "10", strict)
		}
		line = strings.TrimSuffix(strings.TrimSuffix(text, "\n"), "\r")
	}
	status := "00"
	if len(line) > width {
		rest := line[width:]
		file.rest = &rest
		line = line[:width]
		status = "06"
	}
	file.record = line + strings.Repeat(" ", width-len(line))
	return status
}

func fileRecord(name string) string {
	if file, open := cobFiles[name]; open {
		return file.record
	}
	return ""
}

func fileWrite(name, text string, when, lines int, strict bool) string {
	file, open := cobFiles[name]
	if !open || file.mode == "I" {
		return fileStatus(name, "48", strict)
	}
	if file.width > 0 {
		data := text[:min(len(text), file.width)]
		data += strings.Repeat(" ", file.width-len(data))
		if _, err := file.handle.WriteString(data); err != nil {
			return fileStatus(name, "30", strict)
		}
		return "00"
	}
	advance := strings.Repeat("\n", max(lines, 0))
	if lines < 0 {
		advance = "\f"
	} else if lines == 0 {
		advance = "\r"
	}
	out := strings.TrimRight(text, " ")
	if when == 1 {
		out = advance + out
	} else if when == 2 {
		out += advance
	} else {
		out += "\n"
	}
	file.pending = when == 1
	if _, err := file.handle.WriteString(out); err != nil {
		return fileStatus(name, "30", strict)
	}
	return "00"
}
