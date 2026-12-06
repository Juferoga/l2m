package pro.juferoga.migrador.model;

import java.util.List;

public record RenderedMail(String subject, String html, String text, String category, List<InlineImage> images) {

    public RenderedMail(String subject, String html, String text, String category) {
        this(subject, html, text, category, List.of());
    }

    public record InlineImage(String contentId, String filename, String type, byte[] content) {
    }
}
