package pro.juferoga.migrador.model;

import org.eclipse.microprofile.openapi.annotations.enums.SchemaType;
import org.eclipse.microprofile.openapi.annotations.media.Schema;

public record RemigrateRequest(
        @Schema(type = SchemaType.STRING, required = true, enumeration = {"java", "node", "python", "go", "rust"},
                example = "node", description = "Destino nuevo, distinto del destino del proyecto original")
        String targetLanguage) {
}
