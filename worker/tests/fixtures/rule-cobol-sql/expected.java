package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.sql.ResultSet;
import java.sql.SQLException;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.dao.DataAccessException;
import org.springframework.dao.EmptyResultDataAccessException;
import org.springframework.dao.IncorrectResultSizeDataAccessException;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.stereotype.Component;

@Component
public class Clientes implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Clientes.class);

    private final JdbcTemplate jdbcTemplate;

    public Clientes(JdbcTemplate jdbcTemplate) {
        this.jdbcTemplate = jdbcTemplate;
    }

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private int wsId = 1001;
        private String wsNombre = "                    ";
        private BigDecimal wsSaldo = BigDecimal.ZERO;
        private int sqlcode = 0;

        private SqlResult sqlResult = new SqlResult(0, "00000", null);

        void run(String... args) {
            sqlResult = sqlQuery("SELECT NOMBRE, SALDO FROM CLIENTES WHERE ID = ?", wsId);
            sqlcode = sqlResult.code();
            if (sqlResult.code() == 0) {
                wsNombre = sqlText(sqlResult.row()[0], 20);
                wsSaldo = sqlDecimal(sqlResult.row()[1], 2);
            }
            if (sqlcode == 100) {
                logger.info("NO EXISTE");
            } else {
                wsSaldo = fitPic(wsSaldo.add(BigDecimal.TEN), 7, true);
                sqlResult = sqlUpdate("UPDATE CLIENTES SET SALDO = ? WHERE ID = ?", wsSaldo, wsId);
                sqlcode = sqlResult.code();
                sqlResult = sqlCommand("COMMIT");
                sqlcode = sqlResult.code();
            }
        }

        private static BigDecimal fitPic(BigDecimal value, int digits, boolean signed) {
            BigDecimal kept = value.remainder(BigDecimal.TEN.pow(digits));
            return signed ? kept : kept.abs();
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
}
