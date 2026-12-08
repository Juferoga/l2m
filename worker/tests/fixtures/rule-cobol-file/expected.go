package main

import (
	"bufio"
	"errors"
	"fmt"
	"io"
	"log"
	"math/big"
	"os"
	"strings"
)

var codigo = "    "
var monto int64
var regSalida = "                                        "
var wsEstado = "  "
var wsFin = "N"
var wsTotal int64 = 0
var salidaEstado = "00"
var registroLeido = ""

func main() {
	log.SetFlags(0)
	wsEstado = fileOpen("ENTRADA", "entrada.txt", "I", false, false, 0)
	salidaEstado = fileOpen("SALIDA", "salida.txt", "O", false, true, 0)
	if wsEstado != "00" {
		log.Printf("NO SE PUDO ABRIR: %s", wsEstado)
		return
	}
	for wsFin != "S" {
		wsEstado = fileRead("ENTRADA", 11, false, true)
		if wsEstado < "10" {
			registroLeido = fileRecord("ENTRADA")
			codigo = registroLeido[0:4]
			monto = fitPic(big.NewInt(recNum(registroLeido[4:11])), 7, false)
			wsTotal = fitPic(decAdd(big.NewInt(wsTotal), big.NewInt(monto)), 9, false)
			regSalida = fmt.Sprintf("%-40.40s", codigo)
			salidaEstado = fileWrite("SALIDA", regSalida, 0, 0, true)
		} else if wsEstado == "10" {
			wsFin = "S"
		}
	}
	wsEstado = fileClose("ENTRADA", false)
	salidaEstado = fileClose("SALIDA", true)
	log.Printf("TOTAL: %s", fmtPic(big.NewInt(wsTotal), 7, 2, false))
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

func recNum(text string) int64 {
	var value int64
	negative := false
	for at := 0; at < len(text); at++ {
		ch := text[at]
		last := at == len(text)-1
		digit := int64(0)
		switch {
		case ch >= '0' && ch <= '9':
			digit = int64(ch - '0')
		case last && ch >= 'p' && ch <= 'y':
			digit = int64(ch - 'p')
			negative = true
		case last && ch >= 'J' && ch <= 'R':
			digit = int64(ch-'J') + 1
			negative = true
		case last && ch >= 'A' && ch <= 'I':
			digit = int64(ch-'A') + 1
		case last && ch == '}':
			negative = true
		}
		value = value*10 + digit
	}
	if negative {
		return -value
	}
	return value
}

func recDigits(value *big.Int, width int, signed bool) string {
	text := new(big.Int).Abs(value).String()
	if len(text) < width {
		text = strings.Repeat("0", width-len(text)) + text
	}
	text = text[len(text)-width:]
	if signed && value.Sign() < 0 {
		text = text[:width-1] + string(rune(text[width-1]-'0'+'p'))
	}
	return text
}
