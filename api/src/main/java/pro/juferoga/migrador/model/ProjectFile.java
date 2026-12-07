package pro.juferoga.migrador.model;

/**
 * Archivo del zip subido. Tres casos: fuente aceptado (con contenido, se traduce), ignorado (sin contenido) y dato
 * (no se traduce, pero guarda su contenido para copiarlo tal cual en la descarga).
 */
public record ProjectFile(String path, String content, boolean data) {

    public static ProjectFile accepted(String path, String content) {
        return new ProjectFile(path, content, false);
    }

    public static ProjectFile ignored(String path) {
        return new ProjectFile(path, null, false);
    }

    public static ProjectFile data(String path, String content) {
        return new ProjectFile(path, content, true);
    }

    public boolean isIgnored() {
        return content == null || data;
    }

    public ProjectFile withPath(String newPath) {
        return new ProjectFile(newPath, content, data);
    }
}
