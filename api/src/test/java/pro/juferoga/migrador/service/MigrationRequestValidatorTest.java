package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.PayloadTooLargeException;
import pro.juferoga.migrador.model.MigrationRequest;

class MigrationRequestValidatorTest {

    private final MigrationRequestValidator validator = new MigrationRequestValidator();

    @Test
    void acceptsValidRequestAndNormalizesFileName() {
        MigrationRequest request = validator.validate(
                new MigrationRequest("cobol", "java", "IF A > 0\n   DISPLAY A.", "  VALIDA.cbl "));
        assertEquals("VALIDA.cbl", request.fileName());
        assertEquals("cobol", request.sourceLanguage());
    }

    @Test
    void retainIsKeptByDefaultAndCanBeTurnedOff() {
        assertTrue(validator.validate(new MigrationRequest("cobol", "java", "DISPLAY A.", null)).kept());
        assertTrue(validator.validate(new MigrationRequest("cobol", "java", "DISPLAY A.", null, true)).kept());
        assertFalse(validator.validate(new MigrationRequest("cobol", "java", "DISPLAY A.", null, false)).kept());
    }

    @Test
    void displayDefaultsToLoggerAndAcceptsStdout() {
        assertEquals("logger", validator.validate(new MigrationRequest("cobol", "java", "DISPLAY A.", null)).display());
        assertEquals("logger", validator.validate(
                new MigrationRequest("cobol", "java", "DISPLAY A.", null, null, " ")).display());
        assertEquals("stdout", validator.validate(
                new MigrationRequest("cobol", "java", "DISPLAY A.", null, null, "stdout")).display());
    }

    @ParameterizedTest
    @ValueSource(strings = {"STDOUT", "log", "stderr", "printf"})
    void unknownDisplayIsRejected(String display) {
        InvalidRequestException error = assertThrows(InvalidRequestException.class,
                () -> validator.validate(new MigrationRequest("cobol", "java", "DISPLAY A.", null, null, display)));
        assertEquals("invalid_display", error.code());
    }

    @Test
    void blankFileNameBecomesNull() {
        assertNull(validator.validate(new MigrationRequest("delphi", "go", "begin end.", "   ")).fileName());
    }

    @ParameterizedTest
    @ValueSource(strings = {"java", "node", "python", "go", "rust"})
    void acceptsEveryTarget(String target) {
        assertEquals(target, validator.validate(new MigrationRequest("delphi", target, "x := 1;", null))
                .targetLanguage());
    }

    @Test
    void collectsAllDetailsInOneError() {
        InvalidRequestException error = assertThrows(InvalidRequestException.class,
                () -> validator.validate(new MigrationRequest("fortran", "swift", "   ", "../etc/passwd")));
        assertEquals(4, error.details().size(), error.details().toString());
        assertTrue(error.details().get(0).startsWith("sourceLanguage"));
        assertTrue(error.details().get(1).startsWith("targetLanguage"));
        assertTrue(error.details().get(2).startsWith("code"));
        assertTrue(error.details().get(3).startsWith("fileName"));
    }

    @Test
    void languagesAreCaseSensitive() {
        assertThrows(InvalidRequestException.class,
                () -> validator.validate(new MigrationRequest("COBOL", "java", "A", null)));
    }

    @Test
    void nullBodyAndNullFieldsAreRejected() {
        assertThrows(InvalidRequestException.class, () -> validator.validate(null));
        InvalidRequestException error = assertThrows(InvalidRequestException.class,
                () -> validator.validate(new MigrationRequest(null, null, null, null)));
        assertEquals(3, error.details().size());
    }

    @Test
    void rejectsMoreThanFiveThousandLines() {
        String ok = "A\n".repeat(5000);
        validator.validate(new MigrationRequest("cobol", "java", ok, null));
        String tooMany = "A\n".repeat(5001);
        InvalidRequestException error = assertThrows(InvalidRequestException.class,
                () -> validator.validate(new MigrationRequest("cobol", "java", tooMany, null)));
        assertTrue(error.details().get(0).contains("5000"));
    }

    @Test
    void sizeIsMeasuredInUtf8BytesAndAnswers413() {
        String exact = "a".repeat(64 * 1024);
        validator.validate(new MigrationRequest("cobol", "java", exact, null));
        String multiByte = "ñ".repeat(33_000);
        assertTrue(multiByte.length() < 64 * 1024);
        assertThrows(PayloadTooLargeException.class,
                () -> validator.validate(new MigrationRequest("cobol", "java", multiByte, null)));
    }

    @Test
    void rejectsLongFileNames() {
        String name = "a".repeat(101);
        assertThrows(InvalidRequestException.class,
                () -> validator.validate(new MigrationRequest("cobol", "java", "A", name)));
        validator.validate(new MigrationRequest("cobol", "java", "A", "a".repeat(100)));
    }

    @ParameterizedTest
    @ValueSource(strings = {"a b.cbl", "a/b.cbl", "<script>.pas", "nombre;rm", "ñ.cbl"})
    void rejectsFileNamesOutsidePattern(String name) {
        assertThrows(InvalidRequestException.class,
                () -> validator.validate(new MigrationRequest("cobol", "java", "A", name)));
    }

    @Test
    void neverEchoesSubmittedCode() {
        String secret = "SECRETO-1234";
        InvalidRequestException error = assertThrows(InvalidRequestException.class,
                () -> validator.validate(new MigrationRequest(secret, secret, secret + "\n".repeat(6000), secret)));
        assertFalse(error.getMessage().contains(secret));
        error.details().forEach(detail -> assertFalse(detail.contains(secret), detail));
        PayloadTooLargeException tooLarge = assertThrows(PayloadTooLargeException.class,
                () -> validator.validate(new MigrationRequest("cobol", "java", secret.repeat(10_000), null)));
        assertFalse(tooLarge.getMessage().contains(secret));
    }

    @Test
    void controlAndBidiCharactersInCodeAreRejected() {
        InvalidRequestException control = assertThrows(InvalidRequestException.class,
                () -> validator.validate(new MigrationRequest("cobol", "java", "DISPLAY 'A'.\u0001", null)));
        assertTrue(control.details().get(0).startsWith("code: contiene caracteres de control"));
        InvalidRequestException bidi = assertThrows(InvalidRequestException.class,
                () -> validator.validate(new MigrationRequest("delphi", "java", "begin { \u202E } end.", null)));
        assertTrue(bidi.details().get(0).contains("bidireccional"));
        assertThrows(InvalidRequestException.class,
                () -> validator.validate(new MigrationRequest("delphi", "java", "begin\u2066 end.", null)));
        validator.validate(new MigrationRequest("cobol", "java", "\tDISPLAY 'A'.\r\n\f", null));
    }
}
