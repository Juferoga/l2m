package pro.juferoga.migrador.model;

import static org.junit.jupiter.api.Assertions.assertEquals;

import org.junit.jupiter.api.Test;

class EmailMaskTest {

    @Test
    void keepsTwoLettersOfEachPartAndTheTopLevelDomain() {
        assertEquals("an•••@ex•••.com", EmailMask.mask("ana@example.com"));
        assertEquals("lu•••@ej•••.test", EmailMask.mask("luisa.perez@ejemplo.test"));
        assertEquals("ro•••@ma•••.co", EmailMask.mask("rosa@mail.example.co"));
    }

    @Test
    void shortPartsAlwaysHideAtLeastOneCharacter() {
        assertEquals("j•••@gm•••.com", EmailMask.mask("jo@gmail.com"));
        assertEquals("•••@•••.io", EmailMask.mask("a@x.io"));
        assertEquals("•••@b•••.co", EmailMask.mask("a@bc.co"));
        assertEquals("an•••@ab•••.com", EmailMask.mask("ana@abc.com"));
    }

    @Test
    void oddValuesNeverLeakTheWholeText() {
        assertEquals("•••", EmailMask.mask(null));
        assertEquals("•••", EmailMask.mask(""));
        assertEquals("an•••", EmailMask.mask("anonymous"));
        assertEquals("an•••@lo•••", EmailMask.mask("ana@localhost"));
        assertEquals("•••@•••", EmailMask.mask("@"));
        assertEquals("ñu•••@ej•••.test", EmailMask.mask("ñuñez@ejemplo.test"));
    }
}
