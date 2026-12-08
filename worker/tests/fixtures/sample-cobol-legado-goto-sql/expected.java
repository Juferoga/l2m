package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.util.Arrays;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.dao.DataAccessException;
import org.springframework.dao.EmptyResultDataAccessException;
import org.springframework.dao.IncorrectResultSizeDataAccessException;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.stereotype.Component;

@Component
public class CarteraLegado implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(CarteraLegado.class);

    // TODO(legacy2modern): COBOL-REDEFINES (linea 15) 01 WS-BALANCE-TEXT REDEFINES WS-BALANCE PIC X(11).
    // TODO(legacy2modern): COBOL-COPY (linea 12) COPY PARAMETROS.
    // TODO(legacy2modern): COBOL-FILE-IO (linea 9) FD CLIENTES.

    private String regCliente = "                                                                                ";
    private int wsAccountId = 12345678;
    private BigDecimal wsBalance = BigDecimal.ZERO;
    private BigDecimal[] wsMonthTotal = new BigDecimal[12];
    private int wsIndex = 1;
    private String wsStatus = "00";
    private int sqlcode = 0;

    {
        Arrays.fill(wsMonthTotal, BigDecimal.ZERO);
    }

    private final JdbcTemplate jdbcTemplate;
    private SqlResult sqlResult = new SqlResult(0, "00000", null);

    public CarteraLegado(JdbcTemplate jdbcTemplate) {
        this.jdbcTemplate = jdbcTemplate;
    }

    @Override
    public void run(String... args) {
        mainLogic();
    }

    private void mainLogic() {
        // TODO(legacy2modern): COBOL-FILE-IO (linea 22) OPEN INPUT CLIENTES
        sqlResult = sqlQuery("SELECT SALDO FROM CUENTAS WHERE ID = ?", wsAccountId);
        sqlcode = sqlResult.code();
        if (sqlResult.code() == 0) {
            wsBalance = sqlDecimal(sqlResult.row()[0], 2);
        }
        if (wsBalance.compareTo(BigDecimal.ZERO) < 0) {
            // TODO(legacy2modern): COBOL-GOTO (linea 28) GO TO ERROR-EXIT
            //   sin el salto, el flujo sigue de largo; revisar si corresponde return o break
        }
        wsMonthTotal[wsIndex - 1] = fitPic(wsBalance, 7, false);
        logger.info("SALDO CUENTA {}: {}", fmtPic(BigDecimal.valueOf(wsAccountId), 8, 0, false), fmtPic(wsBalance, 9, 2, true));
        // TODO(legacy2modern): COBOL-FILE-IO (linea 32) CLOSE CLIENTES
    }

    private void errorExit() {
        logger.info("SALDO NEGATIVO EN CUENTA {}", fmtPic(BigDecimal.valueOf(wsAccountId), 8, 0, false));
        wsStatus = "99";
        System.exit(0);
    }

    private static BigDecimal fitPic(BigDecimal value, int digits, boolean signed) {
        BigDecimal kept = value.remainder(BigDecimal.TEN.pow(digits));
        return signed ? kept : kept.abs();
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
}
