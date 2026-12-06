pub(super) const SQL_HELPERS: &str = "private record SqlResult(int code, String state, Object[] row) {
}

private SqlResult sqlQuery(String sql, Object... params) {
    try {
        Object[] row = jdbcTemplate.queryForObject(sql, (rs, rowNum) -> sqlRow(rs), params);
        return new SqlResult(0, \"00000\", row);
    } catch (EmptyResultDataAccessException error) {
        return new SqlResult(100, \"02000\", null);
    } catch (IncorrectResultSizeDataAccessException error) {
        return new SqlResult(-811, \"21000\", null);
    } catch (DataAccessException error) {
        return sqlFailure(error);
    }
}

private SqlResult sqlUpdate(String sql, Object... params) {
    try {
        int count = jdbcTemplate.update(sql, params);
        return count == 0 ? new SqlResult(100, \"02000\", null) : new SqlResult(0, \"00000\", null);
    } catch (DataAccessException error) {
        return sqlFailure(error);
    }
}

private SqlResult sqlCommand(String sql) {
    try {
        jdbcTemplate.execute(sql);
        return new SqlResult(0, \"00000\", null);
    } catch (DataAccessException error) {
        return sqlFailure(error);
    }
}

private SqlResult sqlFailure(DataAccessException error) {
    logger.error(\"Error SQL: {}\", error.getMessage());
    if (error.getMostSpecificCause() instanceof SQLException cause) {
        int code = cause.getErrorCode() == 0 ? -1 : -Math.abs(cause.getErrorCode());
        return new SqlResult(code, cause.getSQLState() == null ? \"HY000\" : cause.getSQLState(), null);
    }
    return new SqlResult(-1, \"HY000\", null);
}

private static Object[] sqlRow(ResultSet rs) throws SQLException {
    Object[] row = new Object[rs.getMetaData().getColumnCount()];
    for (int column = 0; column < row.length; column++) {
        row[column] = rs.getObject(column + 1);
    }
    return row;
}

private static BigDecimal sqlDecimal(Object value, int scale) {
    BigDecimal number = value == null ? BigDecimal.ZERO : new BigDecimal(value.toString().trim());
    return number.setScale(scale, RoundingMode.DOWN);
}

private static int sqlInt(Object value) {
    return sqlDecimal(value, 0).intValue();
}

private static long sqlLong(Object value) {
    return sqlDecimal(value, 0).longValue();
}

private static String sqlText(Object value, int width) {
    String text = value == null ? \"\" : value.toString();
    if (width == 0) {
        return text;
    }
    return text.length() >= width ? text.substring(0, width) : text + \" \".repeat(width - text.length());
}";

pub(super) const SQL_CURSORS: &str =
    "private SqlResult sqlOpen(String cursor, String sql, Object... params) {
    try {
        List<Object[]> rows = jdbcTemplate.query(sql, (rs, rowNum) -> sqlRow(rs), params);
        sqlCursors.put(cursor, rows.iterator());
        return new SqlResult(0, \"00000\", null);
    } catch (DataAccessException error) {
        return sqlFailure(error);
    }
}

private SqlResult sqlFetch(String cursor) {
    Iterator<Object[]> rows = sqlCursors.get(cursor);
    if (rows == null) {
        return new SqlResult(-501, \"24501\", null);
    }
    if (!rows.hasNext()) {
        return new SqlResult(100, \"02000\", null);
    }
    return new SqlResult(0, \"00000\", rows.next());
}

private SqlResult sqlClose(String cursor) {
    if (sqlCursors.remove(cursor) == null) {
        return new SqlResult(-501, \"24501\", null);
    }
    return new SqlResult(0, \"00000\", null);
}";
