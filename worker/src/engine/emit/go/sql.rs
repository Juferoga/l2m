pub(super) const SQL_HELPERS: &str = "type sqlOutcome struct {
    code  int
    state string
    row   []any
}

func sqlQuery(query string, columns int, args ...any) sqlOutcome {
    if db == nil {
        return sqlFailure(errors.New(\"sin conexión: llame a UseDB\"))
    }
    row := make([]any, columns)
    targets := make([]any, columns)
    for column := range row {
        targets[column] = &row[column]
    }
    err := db.QueryRow(query, args...).Scan(targets...)
    if errors.Is(err, sql.ErrNoRows) {
        return sqlOutcome{100, \"02000\", nil}
    }
    if err != nil {
        return sqlFailure(err)
    }
    return sqlOutcome{0, \"00000\", row}
}

func sqlUpdate(query string, args ...any) sqlOutcome {
    if db == nil {
        return sqlFailure(errors.New(\"sin conexión: llame a UseDB\"))
    }
    result, err := db.Exec(query, args...)
    if err != nil {
        return sqlFailure(err)
    }
    if count, err := result.RowsAffected(); err == nil && count == 0 {
        return sqlOutcome{100, \"02000\", nil}
    }
    return sqlOutcome{0, \"00000\", nil}
}

func sqlCommand(query string) sqlOutcome {
    if db == nil {
        return sqlFailure(errors.New(\"sin conexión: llame a UseDB\"))
    }
    if _, err := db.Exec(query); err != nil {
        return sqlFailure(err)
    }
    return sqlOutcome{0, \"00000\", nil}
}

func sqlFailure(err error) sqlOutcome {
    log.Printf(\"Error SQL: %v\", err)
    return sqlOutcome{-1, \"HY000\", nil}
}

func sqlString(value any) string {
    switch typed := value.(type) {
    case nil:
        return \"\"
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
    negative := strings.HasPrefix(text, \"-\")
    text = strings.TrimLeft(text, \"+-\")
    whole, fraction, _ := strings.Cut(text, \".\")
    if len(fraction) < scale {
        fraction += strings.Repeat(\"0\", scale-len(fraction))
    }
    digits := whole + fraction[:scale]
    if digits == \"\" {
        return 0
    }
    scaled, err := strconv.ParseInt(digits, 10, 64)
    if err != nil {
        panic(\"valor decimal inválido: \" + text)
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
    return string(runes) + strings.Repeat(\" \", width-len(runes))
}";

pub(super) const SQL_CURSORS: &str = "func sqlOpen(name, query string, args ...any) sqlOutcome {
    if db == nil {
        return sqlFailure(errors.New(\"sin conexión: llame a UseDB\"))
    }
    rows, err := db.Query(query, args...)
    if err != nil {
        return sqlFailure(err)
    }
    if previous, found := sqlCursors[name]; found {
        previous.Close()
    }
    sqlCursors[name] = rows
    return sqlOutcome{0, \"00000\", nil}
}

func sqlFetch(name string, columns int) sqlOutcome {
    rows, found := sqlCursors[name]
    if !found {
        return sqlOutcome{-501, \"24501\", nil}
    }
    if !rows.Next() {
        if err := rows.Err(); err != nil {
            return sqlFailure(err)
        }
        return sqlOutcome{100, \"02000\", nil}
    }
    row := make([]any, columns)
    targets := make([]any, columns)
    for column := range row {
        targets[column] = &row[column]
    }
    if err := rows.Scan(targets...); err != nil {
        return sqlFailure(err)
    }
    return sqlOutcome{0, \"00000\", row}
}

func sqlClose(name string) sqlOutcome {
    rows, found := sqlCursors[name]
    if !found {
        return sqlOutcome{-501, \"24501\", nil}
    }
    delete(sqlCursors, name)
    if err := rows.Close(); err != nil {
        return sqlFailure(err)
    }
    return sqlOutcome{0, \"00000\", nil}
}";
