package pro.juferoga.migrador.model;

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
