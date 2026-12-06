package pro.juferoga.migrador.model;

import java.util.List;

public record ProjectArchive(List<ProjectFile> files, int accepted, int lines) {

    public ProjectArchive {
        files = List.copyOf(files);
    }

    public List<String> ignored() {
        return files.stream().filter(ProjectFile::isIgnored).map(ProjectFile::path).toList();
    }
}
