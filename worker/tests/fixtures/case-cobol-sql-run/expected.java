package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.util.HashMap;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.dao.DataAccessException;
import org.springframework.dao.EmptyResultDataAccessException;
import org.springframework.dao.IncorrectResultSizeDataAccessException;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.stereotype.Component;

@Component
public class CuentasSql implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(CuentasSql.class);

    private final JdbcTemplate jdbcTemplate;

    public CuentasSql(JdbcTemplate jdbcTemplate) {
        this.jdbcTemplate = jdbcTemplate;
    }

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private int wsId = 1001;
        private String wsNombre = "            ";
        private BigDecimal wsSaldo = BigDecimal.ZERO;
        private String wsNota = "it's */ ${x} \\u000a \"q\" ";
        private int wsInd = 0;
        private int wsFilas = 0;
        private int sqlcode = 0;

        private final Map<String, Iterator<Object[]>> sqlCursors = new HashMap<>();
        private SqlResult sqlResult = new SqlResult(0, "00000", null);

        void run(String... args) {
            sqlResult = sqlQuery("SELECT NOMBRE, SALDO FROM CUENTAS WHERE ID = ?", wsId);
            sqlcode = sqlResult.code();
            if (sqlResult.code() == 0) {
                wsNombre = sqlText(sqlResult.row()[0], 12);
                if (sqlResult.row()[1] == null) {
                    wsInd = -1;
                } else {
                    wsInd = 0;
                    wsSaldo = sqlDecimal(sqlResult.row()[1], 2);
                }
            }
            logger.info("SELECT {} {}|{} {}", fmtPic(BigDecimal.valueOf(sqlcode), 9, 0, true), wsNombre, fmtPic(wsSaldo, 7, 2, true), fmtPic(BigDecimal.valueOf(wsInd), 4, 0, true));
            sqlResult = sqlQuery("SELECT NOTA FROM CUENTAS WHERE ID = ?", wsId);
            sqlcode = sqlResult.code();
            if (sqlResult.code() == 0) {
                if (sqlResult.row()[0] == null) {
                    wsInd = -1;
                } else {
                    wsInd = 0;
                    wsNota = sqlText(sqlResult.row()[0], 24);
                }
            }
            logger.info("NOTA {} {} {}", fmtPic(BigDecimal.valueOf(sqlcode), 9, 0, true), fmtPic(BigDecimal.valueOf(wsInd), 4, 0, true), wsNota);
            wsSaldo = fitPic(wsSaldo.add(new BigDecimal("100.25")), 7, true);
            sqlResult = sqlUpdate("UPDATE CUENTAS SET SALDO = ?, NOTA = ? WHERE ID = ? AND NOMBRE <> 'O''Brien */ ${y} \\u000a \"z\"'", wsSaldo, wsNota, wsId);
            sqlcode = sqlResult.code();
            logger.info("UPDATE {}", fmtPic(BigDecimal.valueOf(sqlcode), 9, 0, true));
            sqlResult = sqlUpdate("INSERT INTO MOVIMIENTOS (CUENTA, MONTO, NOTA) VALUES (?, ?, 'abono')", wsId, wsSaldo);
            sqlcode = sqlResult.code();
            logger.info("INSERT {}", fmtPic(BigDecimal.valueOf(sqlcode), 9, 0, true));
            sqlResult = sqlUpdate("DELETE FROM PENDIENTES WHERE CUENTA = ?", wsId);
            sqlcode = sqlResult.code();
            logger.info("DELETE {}", fmtPic(BigDecimal.valueOf(sqlcode), 9, 0, true));
            wsId = 9999;
            sqlResult = sqlQuery("SELECT NOMBRE FROM CUENTAS WHERE ID = ?", wsId);
            sqlcode = sqlResult.code();
            if (sqlResult.code() == 0) {
                wsNombre = sqlText(sqlResult.row()[0], 12);
            }
            if (sqlcode == 100) {
                logger.info("NO ENCONTRADO {} {}", fmtPic(BigDecimal.valueOf(wsId), 6, 0, false), wsNombre);
            }
            sqlResult = sqlOpen("C1", "SELECT ID, SALDO FROM CUENTAS WHERE SALDO > ? ORDER BY ID", wsSaldo);
            sqlcode = sqlResult.code();
            while (sqlcode == 0) {
                sqlResult = sqlFetch("C1");
                sqlcode = sqlResult.code();
                if (sqlResult.code() == 0) {
                    wsId = sqlInt(sqlResult.row()[0]);
                    wsSaldo = sqlDecimal(sqlResult.row()[1], 2);
                }
                if (sqlcode == 0) {
                    wsFilas = (int) fitInt(wsFilas + 1, 3, false);
                    logger.info("FILA {} {}", fmtPic(BigDecimal.valueOf(wsId), 6, 0, false), fmtPic(wsSaldo, 7, 2, true));
                }
            }
            logger.info("FIN CURSOR {}", fmtPic(BigDecimal.valueOf(sqlcode), 9, 0, true));
            sqlResult = sqlClose("C1");
            sqlcode = sqlResult.code();
            sqlResult = sqlCommand("COMMIT");
            sqlcode = sqlResult.code();
            logger.info("FILAS {} {}", fmtPic(BigDecimal.valueOf(wsFilas), 3, 0, false), fmtPic(BigDecimal.valueOf(sqlcode), 9, 0, true));
        }

        private static BigDecimal fitPic(BigDecimal value, int digits, boolean signed) {
            BigDecimal kept = value.remainder(BigDecimal.TEN.pow(digits));
            return signed ? kept : kept.abs();
        }

        private static long fitInt(long value, int digits, boolean signed) {
            long kept = value % (long) Math.pow(10, digits);
            return signed ? kept : Math.abs(kept);
        }

        private static String fmtPic(BigDecimal value, int digits, int scale, boolean signed) {
            String text = value.abs().setScale(scale, RoundingMode.DOWN).unscaledValue().toString();
            int width = digits + scale;
            text = "0".repeat(Math.max(0, width - text.length())) + text;
            text = text.substring(text.length() - width);
            if (scale > 0) {
                text = text.substring(0, digits) + "." + text.substring(digits);
            }
            if (!signed) {
                return text;
            }
            return (value.signum() < 0 ? "-" : "+") + text;
        }

        private record SqlResult(int code, String state, Object[] row) {
        }

        private SqlResult sqlQuery(String sql, Object... params) {
            try {
                Object[] row = jdbcTemplate.queryForObject(sql, (rs, rowNum) -> sqlRow(rs), params);
                return new SqlResult(0, "00000", row);
            } catch (EmptyResultDataAccessException error) {
                return new SqlResult(100, "02000", null);
            } catch (IncorrectResultSizeDataAccessException error) {
                return new SqlResult(-811, "21000", null);
            } catch (DataAccessException error) {
                return sqlFailure(error);
            }
        }

        private SqlResult sqlUpdate(String sql, Object... params) {
            try {
                int count = jdbcTemplate.update(sql, params);
                return count == 0 ? new SqlResult(100, "02000", null) : new SqlResult(0, "00000", null);
            } catch (DataAccessException error) {
                return sqlFailure(error);
            }
        }

        private SqlResult sqlCommand(String sql) {
            try {
                jdbcTemplate.execute(sql);
                return new SqlResult(0, "00000", null);
            } catch (DataAccessException error) {
                return sqlFailure(error);
            }
        }

        private SqlResult sqlFailure(DataAccessException error) {
            logger.error("Error SQL: {}", error.getMessage());
            if (error.getMostSpecificCause() instanceof SQLException cause) {
                int code = cause.getErrorCode() == 0 ? -1 : -Math.abs(cause.getErrorCode());
                return new SqlResult(code, cause.getSQLState() == null ? "HY000" : cause.getSQLState(), null);
            }
            return new SqlResult(-1, "HY000", null);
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
            String text = value == null ? "" : value.toString();
            if (width == 0) {
                return text;
            }
            return text.length() >= width ? text.substring(0, width) : text + " ".repeat(width - text.length());
        }

        private SqlResult sqlOpen(String cursor, String sql, Object... params) {
            try {
                List<Object[]> rows = jdbcTemplate.query(sql, (rs, rowNum) -> sqlRow(rs), params);
                sqlCursors.put(cursor, rows.iterator());
                return new SqlResult(0, "00000", null);
            } catch (DataAccessException error) {
                return sqlFailure(error);
            }
        }

        private SqlResult sqlFetch(String cursor) {
            Iterator<Object[]> rows = sqlCursors.get(cursor);
            if (rows == null) {
                return new SqlResult(-501, "24501", null);
            }
            if (!rows.hasNext()) {
                return new SqlResult(100, "02000", null);
            }
            return new SqlResult(0, "00000", rows.next());
        }

        private SqlResult sqlClose(String cursor) {
            if (sqlCursors.remove(cursor) == null) {
                return new SqlResult(-501, "24501", null);
            }
            return new SqlResult(0, "00000", null);
        }
    }
}
