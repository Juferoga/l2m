package pro.juferoga.migrador.model;

public record CachedBody(String body, String etag, boolean immutable) {
}
