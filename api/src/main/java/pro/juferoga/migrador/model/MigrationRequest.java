package pro.juferoga.migrador.model;

import org.eclipse.microprofile.openapi.annotations.media.Schema;

public record MigrationRequest(String sourceLanguage, String targetLanguage, String code, String fileName,
        @Schema(description = "false: se borra al pasar la ventana corta de retención", defaultValue = "true")
        Boolean retain,
        @Schema(description = "Salida de DISPLAY y WriteLn en el código generado", enumeration = {"logger", "stdout"},
                defaultValue = "logger")
        String display) {

    public MigrationRequest(String sourceLanguage, String targetLanguage, String code, String fileName,
            Boolean retain) {
        this(sourceLanguage, targetLanguage, code, fileName, retain, null);
    }

    public MigrationRequest(String sourceLanguage, String targetLanguage, String code, String fileName) {
        this(sourceLanguage, targetLanguage, code, fileName, null);
    }

    public boolean kept() {
        return !Boolean.FALSE.equals(retain);
    }
}
