package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.sun.net.httpserver.HttpServer;
import java.net.InetSocketAddress;
import java.net.ServerSocket;
import java.net.URI;
import java.nio.charset.StandardCharsets;
import java.time.Duration;
import java.util.ArrayDeque;
import java.util.Deque;
import java.util.concurrent.atomic.AtomicReference;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.model.RenderedMail;

class MailtrapClientTest {

    private static final RenderedMail MAIL = new RenderedMail("Hola\r\nBcc: otro@ejemplo.test", "<p>hola</p>",
            "hola", "usuario-nuevo");

    private final ObjectMapper mapper = new ObjectMapper();
    private final Deque<Integer> statuses = new ArrayDeque<>();
    private final AtomicReference<String> lastBody = new AtomicReference<>();
    private final AtomicReference<String> lastAuth = new AtomicReference<>();
    private HttpServer server;
    private MailtrapClient client;

    @BeforeEach
    void setUp() throws Exception {
        server = HttpServer.create(new InetSocketAddress("127.0.0.1", 0), 0);
        server.createContext("/api/send", exchange -> {
            lastAuth.set(exchange.getRequestHeaders().getFirst("Authorization"));
            lastBody.set(new String(exchange.getRequestBody().readAllBytes(), StandardCharsets.UTF_8));
            int status = statuses.isEmpty() ? 200 : statuses.poll();
            byte[] body = (status == 200 ? "{\"success\":true,\"message_ids\":[\"abc-123\"]}"
                    : "{\"success\":false,\"errors\":[\"x\"]}").getBytes(StandardCharsets.UTF_8);
            exchange.sendResponseHeaders(status, body.length);
            exchange.getResponseBody().write(body);
            exchange.close();
        });
        server.start();
        client = new MailtrapClient(MailFixtures.settings(), URI.create("http://127.0.0.1:"
                + server.getAddress().getPort() + "/api/send"), Duration.ofSeconds(2));
    }

    @AfterEach
    void tearDown() {
        server.stop(0);
    }

    @Test
    void sendsTheMailtrapPayloadAndReturnsTheMessageIds() throws Exception {
        assertEquals("abc-123", client.send("ana@ejemplo.test", MAIL));

        assertEquals("Bearer token-de-prueba", lastAuth.get());
        JsonNode body = mapper.readTree(lastBody.get());
        assertEquals("no-reply@juferoga.pro", body.path("from").path("email").asText());
        assertEquals("Legacy2Modern", body.path("from").path("name").asText());
        assertEquals("ana@ejemplo.test", body.path("to").get(0).path("email").asText());
        assertEquals("Hola Bcc: otro@ejemplo.test", body.path("subject").asText());
        assertEquals("<p>hola</p>", body.path("html").asText());
        assertEquals("hola", body.path("text").asText());
        assertEquals("usuario-nuevo", body.path("category").asText());
        assertTrue(body.path("attachments").isMissingNode());
    }

    @Test
    void inlineImagesTravelAsCidAttachments() throws Exception {
        RenderedMail mail = new MailRenderer(MailFixtures.settings()).userRegistered(MailFixtures.user());

        client.send("ana@ejemplo.test", mail);

        JsonNode attachment = mapper.readTree(lastBody.get()).path("attachments").get(0);
        assertEquals("inline", attachment.path("disposition").asText());
        assertEquals("l2m-isotipo", attachment.path("content_id").asText());
        assertEquals("image/png", attachment.path("type").asText());
        assertEquals("isotipo.png", attachment.path("filename").asText());
        byte[] png = java.util.Base64.getDecoder().decode(attachment.path("content").asText());
        assertEquals((byte) 0x89, png[0]);
        assertEquals('P', png[1]);
    }

    @Test
    void authorUrlMustBeAPlainHttpsLink() {
        assertThrows(IllegalStateException.class, () -> new MailSettings(true, "t", "a@ejemplo.test", "", 1, null,
                "ejemplo.test", MailSettings.BOGOTA, 1, 1, 1, 1, 1, Duration.ofHours(1), Duration.ofDays(2),
                "javascript:alert(1)"));
        assertThrows(IllegalStateException.class, () -> new MailSettings(true, "t", "a@ejemplo.test", "", 1, null,
                "ejemplo.test", MailSettings.BOGOTA, 1, 1, 1, 1, 1, Duration.ofHours(1), Duration.ofDays(2),
                "https://x.test/\"><script>"));
    }

    @Test
    void serverErrorsAndRateLimitsAreRetryable() {
        statuses.add(503);
        statuses.add(429);
        assertTrue(assertThrows(MailSender.MailSendException.class, () -> client.send("a@ejemplo.test", MAIL))
                .retryable());
        assertTrue(assertThrows(MailSender.MailSendException.class, () -> client.send("a@ejemplo.test", MAIL))
                .retryable());
    }

    @Test
    void rejectedRequestsAreNotRetried() {
        statuses.add(401);
        MailSender.MailSendException error = assertThrows(MailSender.MailSendException.class,
                () -> client.send("a@ejemplo.test", MAIL));
        assertFalse(error.retryable());
        assertEquals("Mailtrap respondio HTTP 401", error.getMessage());
    }

    @Test
    void anUnreachableMailtrapIsRetryable() throws Exception {
        int port;
        try (ServerSocket socket = new ServerSocket(0)) {
            port = socket.getLocalPort();
        }
        MailtrapClient down = new MailtrapClient(MailFixtures.settings(),
                URI.create("http://127.0.0.1:" + port + "/api/send"), Duration.ofSeconds(1));

        MailSender.MailSendException error = assertThrows(MailSender.MailSendException.class,
                () -> down.send("a@ejemplo.test", MAIL));
        assertTrue(error.retryable());
        assertFalse(error.getMessage().contains("a@ejemplo.test"));
    }

    @Test
    void senderAddressIsParsedFromMailFrom() {
        String[] named = MailSettings.parseFrom("Legacy2Modern <no-reply@juferoga.pro>");
        assertEquals("no-reply@juferoga.pro", named[0]);
        assertEquals("Legacy2Modern", named[1]);
        assertEquals("solo@ejemplo.test", MailSettings.parseFrom("solo@ejemplo.test")[0]);
        assertEquals("no-reply@juferoga.pro", MailSettings.parseFrom(" ")[0]);
        assertThrows(IllegalStateException.class, () -> new MailSettings(true, "t", "no es correo", "", 1, null,
                "ejemplo.test", MailSettings.BOGOTA, 1, 1, 1, 1, 1, Duration.ofHours(1), Duration.ofDays(1),
                MailSettings.DEFAULT_AUTHOR_URL));
        assertThrows(IllegalStateException.class, () -> new MailSettings(true, "t", "a@ejemplo.test", "", 1, null,
                "evil.test/\"><script>", MailSettings.BOGOTA, 1, 1, 1, 1, 1, Duration.ofHours(1),
                Duration.ofDays(1), MailSettings.DEFAULT_AUTHOR_URL));
    }

    @Test
    void masksEmailsForReports() {
        assertEquals("r***@ejemplo.test", MailText.mask("raiz.admin@ejemplo.test"));
        assertEquals("***", MailText.mask(null));
        assertFalse(MailText.email("anonymous"));
        assertFalse(MailText.email("a@b"));
        assertTrue(MailText.email("ana.maria+l2m@ejemplo.test"));
    }
}
