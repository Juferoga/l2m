package pro.juferoga.migrador.service;

import jakarta.enterprise.context.ApplicationScoped;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Pattern;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.PayloadTooLargeException;
import pro.juferoga.migrador.model.CodeStats;
import pro.juferoga.migrador.model.DisplayModes;
import pro.juferoga.migrador.model.Languages;
import pro.juferoga.migrador.model.MigrationRequest;

@ApplicationScoped
public class MigrationRequestValidator {

    public static final int MAX_CODE_BYTES = 64 * 1024;
    public static final int MAX_LINES = 5000;
    public static final int MAX_FILE_NAME = 100;

    private static final Pattern FILE_NAME = Pattern.compile("^[A-Za-z0-9._-]+$");

    public MigrationRequest validate(MigrationRequest request) {
        if (request == null) {
            throw new InvalidRequestException("La solicitud no es valida", List.of("body: es obligatorio"));
        }
        if (CodeStats.utf8Bytes(request.code()) > MAX_CODE_BYTES) {
            throw new PayloadTooLargeException("code supera el maximo de 64 KiB en UTF-8");
        }
        String display = DisplayModes.require(request.display());
        List<String> details = new ArrayList<>();
        if (!Languages.isSource(request.sourceLanguage())) {
            details.add("sourceLanguage: debe ser " + String.join(" | ", Languages.SOURCES));
        }
        if (!Languages.isTarget(request.targetLanguage())) {
            details.add("targetLanguage: debe ser " + String.join(" | ", Languages.TARGETS));
        }
        if (request.code() == null || request.code().isBlank()) {
            details.add("code: no puede estar vacio");
        } else if (CodeStats.lines(request.code()) > MAX_LINES) {
            details.add("code: supera el maximo de " + MAX_LINES + " lineas");
        } else {
            SourceText.Problem problem = SourceText.problem(request.code());
            if (problem == SourceText.Problem.CONTROL) {
                details.add("code: contiene caracteres de control no permitidos (solo tab, salto de linea, retorno y salto de pagina)");
            } else if (problem == SourceText.Problem.BIDI) {
                details.add("code: contiene caracteres de control bidireccional (U+202A-U+202E, U+2066-U+2069)");
            }
        }
        String fileName = normalizeFileName(request.fileName());
        if (fileName != null) {
            if (fileName.length() > MAX_FILE_NAME) {
                details.add("fileName: maximo " + MAX_FILE_NAME + " caracteres");
            } else if (!FILE_NAME.matcher(fileName).matches()) {
                details.add("fileName: solo letras, numeros, punto, guion y guion bajo");
            }
        }
        if (!details.isEmpty()) {
            throw new InvalidRequestException("La solicitud no es valida", details);
        }
        return new MigrationRequest(request.sourceLanguage(), request.targetLanguage(), request.code(), fileName,
                request.retain(), display);
    }

    private static String normalizeFileName(String fileName) {
        if (fileName == null) {
            return null;
        }
        String trimmed = fileName.strip();
        return trimmed.isEmpty() ? null : trimmed;
    }
}
