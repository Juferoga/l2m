package pro.juferoga.migrador.model;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.List;
import org.junit.jupiter.api.Test;

class OwnerViewTest {

    private static final Job JOB = new Job("j", null, null, null, null, "done", null, null, null, null, null, null,
            false, null);
    private static final ProjectJob PROJECT = new ProjectJob("p", null, null, null, null, "done", null, null, null,
            null, null, false, null);

    @Test
    void jobsShowTheOwnerMaskedWithNameAndWhetherItIsTheViewer() {
        Job owned = JOB.withOwner("ana@ejemplo.test").withOwnerName("Ana");
        Job seenByAna = owned.seenBy("ana@ejemplo.test");
        assertEquals("an•••@ej•••.test", seenByAna.owner());
        assertEquals("Ana", seenByAna.ownerName());
        assertTrue(seenByAna.ownerSelf());
        assertFalse(owned.seenBy("luis@ejemplo.test").ownerSelf());
        assertEquals("Ana", seenByAna.withEvents(List.of()).withoutDetail().ownerName());
        assertSame(JOB, JOB.seenBy("ana@ejemplo.test"));
    }

    @Test
    void projectsShowTheOwnerTheSameWay() {
        ProjectJob owned = PROJECT.withOwner("luis@ejemplo.test").withOwnerName(null);
        ProjectJob seen = owned.seenBy("luis@ejemplo.test").withoutResult().withoutContents().withEvents(null);
        assertEquals("lu•••@ej•••.test", seen.owner());
        assertTrue(seen.ownerSelf());
        assertEquals(null, seen.ownerName());
        assertFalse(owned.seenBy("ana@ejemplo.test").ownerSelf());
        assertSame(PROJECT, PROJECT.seenBy("luis@ejemplo.test"));
    }
}
