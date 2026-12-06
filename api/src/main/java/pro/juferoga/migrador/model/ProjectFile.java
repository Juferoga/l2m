package pro.juferoga.migrador.model;

public record ProjectFile(String path, String content) {

    public static ProjectFile accepted(String path, String content) {
        return new ProjectFile(path, content);
    }

    public static ProjectFile ignored(String path) {
        return new ProjectFile(path, null);
    }

    public boolean isIgnored() {
        return content == null;
    }

    public ProjectFile withPath(String newPath) {
        return new ProjectFile(newPath, content);
    }
}
