package pro.juferoga.migrador.model;

import static org.junit.jupiter.api.Assertions.assertEquals;

import org.junit.jupiter.api.Test;

class CodeStatsTest {

    @Test
    void countsLinesIgnoringTrailingNewline() {
        assertEquals(0, CodeStats.lines(""));
        assertEquals(1, CodeStats.lines("A"));
        assertEquals(1, CodeStats.lines("A\n"));
        assertEquals(3, CodeStats.lines("A\r\nB\nC\n"));
        assertEquals(3, CodeStats.lines("A\n\nB"));
    }

    @Test
    void measuresUtf8Bytes() {
        assertEquals(2, CodeStats.utf8Bytes("ñ"));
        assertEquals(0, CodeStats.utf8Bytes(null));
    }
}
