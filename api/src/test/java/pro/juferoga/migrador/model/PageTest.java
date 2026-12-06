package pro.juferoga.migrador.model;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;
import org.junit.jupiter.api.Test;

class PageTest {

    @Test
    void aShortFirstPageIsTheWholeListSoItSkipsTheCount() {
        AtomicInteger counts = new AtomicInteger();
        Page<String> page = Page.of(List.of("a", "b"), 20, 0, () -> counts.incrementAndGet() * 1000L);
        assertEquals(2, page.total());
        assertEquals(0, counts.get());
    }

    @Test
    void aShortLaterPageAddsTheOffset() {
        AtomicInteger counts = new AtomicInteger();
        Page<String> page = Page.of(List.of("a"), 20, 40, () -> counts.incrementAndGet() * 1000L);
        assertEquals(41, page.total());
        assertEquals(0, counts.get());
    }

    @Test
    void anEmptyFirstPageMeansNoRows() {
        assertEquals(0, Page.of(List.of(), 20, 0, () -> 99L).total());
    }

    @Test
    void aFullPageOrAPageBeyondTheEndStillCounts() {
        assertEquals(137, Page.of(List.of("a", "b"), 2, 0, () -> 137L).total());
        assertEquals(37, Page.of(List.of(), 20, 100, () -> 37L).total());
    }
}
