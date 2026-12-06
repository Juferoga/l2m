pub(super) const SQL_HELPERS: &str = "async function sqlQuery(sql, params) {
    try {
        const { rows } = await db.query(sql, params);
        if (rows.length === 0) {
            return { code: 100, state: \"02000\", row: null };
        }
        if (rows.length > 1) {
            return { code: -811, state: \"21000\", row: null };
        }
        return { code: 0, state: \"00000\", row: rows[0] };
    } catch (error) {
        return sqlFailure(error);
    }
}

async function sqlUpdate(sql, params) {
    try {
        const { rowCount } = await db.query(sql, params);
        if (rowCount === 0) {
            return { code: 100, state: \"02000\", row: null };
        }
        return { code: 0, state: \"00000\", row: null };
    } catch (error) {
        return sqlFailure(error);
    }
}

async function sqlCommand(sql) {
    try {
        await db.query(sql, []);
        return { code: 0, state: \"00000\", row: null };
    } catch (error) {
        return sqlFailure(error);
    }
}

function sqlFailure(error) {
    logger.error(`Error SQL: ${error?.message ?? error}`);
    const state = typeof error?.sqlState === \"string\" ? error.sqlState : \"HY000\";
    return { code: -1, state, row: null };
}

function sqlScaled(value, scale) {
    if (value === null || value === undefined) {
        return 0n;
    }
    let text = String(value).trim();
    if (/e/i.test(text)) {
        text = Number(text).toFixed(scale);
    }
    const match = /^([+-]?)(\\d*)(?:\\.(\\d*))?$/.exec(text);
    if (!match) {
        throw new Error(`valor decimal inválido: ${text}`);
    }
    const digits = `${match[2] || \"0\"}${(match[3] ?? \"\").padEnd(scale, \"0\").slice(0, scale)}`;
    const scaled = BigInt(digits);
    return match[1] === \"-\" ? -scaled : scaled;
}

function sqlInt(value) {
    return Number(sqlScaled(value, 0));
}

function sqlText(value, width) {
    const text = value === null || value === undefined ? \"\" : String(value);
    return width === 0 ? text : text.padEnd(width).slice(0, width);
}";

pub(super) const SQL_CURSORS: &str = "async function sqlOpen(cursor, sql, params) {
    try {
        const { rows } = await db.query(sql, params);
        sqlCursors.set(cursor, { rows, next: 0 });
        return { code: 0, state: \"00000\", row: null };
    } catch (error) {
        return sqlFailure(error);
    }
}

function sqlFetch(cursor) {
    const open = sqlCursors.get(cursor);
    if (!open) {
        return { code: -501, state: \"24501\", row: null };
    }
    if (open.next >= open.rows.length) {
        return { code: 100, state: \"02000\", row: null };
    }
    const row = open.rows[open.next];
    open.next += 1;
    return { code: 0, state: \"00000\", row };
}

function sqlClose(cursor) {
    if (!sqlCursors.delete(cursor)) {
        return { code: -501, state: \"24501\", row: null };
    }
    return { code: 0, state: \"00000\", row: null };
}";
