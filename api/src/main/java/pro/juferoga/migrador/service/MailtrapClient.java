package pro.juferoga.migrador.service;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.io.IOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;
import java.util.ArrayList;
import java.util.Base64;
import java.util.List;
import pro.juferoga.migrador.config.MailConfig;
import pro.juferoga.migrador.model.RenderedMail;

@ApplicationScoped
public class MailtrapClient implements MailSender {

    private final ObjectMapper mapper = new ObjectMapper();
    private final HttpClient http;
    private final URI endpoint;
    private final Duration timeout;
    private final MailSettings settings;

    @Inject
    public MailtrapClient(MailConfig config) {
        this(MailSettings.of(config), URI.create(config.endpoint()), Duration.ofMillis(config.timeoutMs()));
    }

    public MailtrapClient(MailSettings settings, URI endpoint, Duration timeout) {
        this.settings = settings;
        this.endpoint = endpoint;
        this.timeout = timeout;
        this.http = HttpClient.newBuilder().connectTimeout(timeout).followRedirects(HttpClient.Redirect.NEVER)
                .build();
    }

    String body(String to, RenderedMail mail) {
        ObjectNode root = mapper.createObjectNode();
        ObjectNode from = root.putObject("from");
        from.put("email", settings.fromEmail());
        if (!settings.fromName().isEmpty()) {
            from.put("name", settings.fromName());
        }
        root.putArray("to").addObject().put("email", to);
        root.put("subject", MailText.subject(mail.subject()));
        root.put("html", mail.html());
        root.put("text", mail.text());
        root.put("category", mail.category());
        if (!mail.images().isEmpty()) {
            ArrayNode attachments = root.putArray("attachments");
            for (RenderedMail.InlineImage image : mail.images()) {
                attachments.addObject().put("content", Base64.getEncoder().encodeToString(image.content()))
                        .put("filename", image.filename()).put("type", image.type()).put("disposition", "inline")
                        .put("content_id", image.contentId());
            }
        }
        return root.toString();
    }

    @Override
    public String send(String to, RenderedMail mail) {
        HttpRequest request = HttpRequest.newBuilder(endpoint).timeout(timeout)
                .header("Authorization", "Bearer " + settings.apiToken())
                .header("Content-Type", "application/json").header("Accept", "application/json")
                .POST(HttpRequest.BodyPublishers.ofString(body(to, mail))).build();
        HttpResponse<String> response;
        try {
            response = http.send(request, HttpResponse.BodyHandlers.ofString());
        } catch (IOException exception) {
            throw new MailSendException("Mailtrap sin respuesta: " + exception.getClass().getSimpleName(), true);
        } catch (InterruptedException exception) {
            Thread.currentThread().interrupt();
            throw new MailSendException("Envio interrumpido", true);
        }
        return messageIds(response.statusCode(), response.body());
    }

    String messageIds(int status, String body) {
        if (status >= 200 && status < 300) {
            List<String> ids = new ArrayList<>();
            try {
                JsonNode node = mapper.readTree(body == null ? "{}" : body).path("message_ids");
                node.forEach(id -> ids.add(id.asText()));
            } catch (IOException exception) {
                return "";
            }
            return String.join(",", ids);
        }
        boolean retryable = status == 408 || status == 429 || status >= 500;
        throw new MailSendException("Mailtrap respondio HTTP " + status, retryable);
    }
}
