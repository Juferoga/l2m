package pro.juferoga.migrador.service;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import io.quarkus.qute.Engine;
import io.quarkus.qute.HtmlEscaper;
import io.quarkus.qute.ReflectionValueResolver;
import io.quarkus.qute.Template;
import io.quarkus.qute.TemplateLocator;
import io.quarkus.qute.ValueResolvers;
import io.quarkus.qute.Variant;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.Reader;
import java.io.StringReader;
import java.nio.charset.StandardCharsets;
import java.text.NumberFormat;
import java.time.Instant;
import java.time.format.DateTimeFormatter;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Optional;
import java.util.Properties;
import pro.juferoga.migrador.model.MailProject;
import pro.juferoga.migrador.model.MailUser;
import pro.juferoga.migrador.model.RenderedMail;

public class MailRenderer {

    public static final String ROOT = "templates/";
    public static final String THEME = "mail/tema.properties";
    public static final String MESSAGES = "mail/mensajes.properties";
    public static final Locale SPANISH = Locale.forLanguageTag("es-CO");
    public static final String LOGO_ID = "l2m-isotipo";
    public static final String LOGO_FILE = "isotipo@2x.png";
    public static final String LOGO_CID = "cid:" + LOGO_ID;

    private static final int MAX_NAME = 80;
    private static final int MAX_PROJECT = 60;
    private static final DateTimeFormatter DATE = DateTimeFormatter.ofPattern("d 'de' MMMM 'de' yyyy, h:mm a",
            SPANISH);

    private final ObjectMapper mapper = new ObjectMapper();
    private final MailSettings settings;
    private final Engine engine;
    private final Map<String, String> theme;
    private final Map<String, String> messages;
    private final RenderedMail.InlineImage logo;
    private final List<Link> links;

    public record Link(String nombre, String url) {
    }

    public MailRenderer(MailSettings settings) {
        this.settings = settings;
        this.theme = load(THEME);
        this.messages = load(MESSAGES);
        this.links = links(messages.getOrDefault("autor_redes", ""));
        this.logo = new RenderedMail.InlineImage(LOGO_ID, "isotipo.png", "image/png", bytes("mail/" + LOGO_FILE));
        this.engine = Engine.builder().addDefaults().addValueResolver(ValueResolvers.rawResolver())
                .addValueResolver(new ReflectionValueResolver())
                .addResultMapper(new HtmlEscaper(List.of(Variant.TEXT_HTML))).addLocator(new ClasspathLocator())
                .removeStandaloneLines(true).strictRendering(true).build();
    }

    public RenderedMail userRegistered(MailUser user) {
        String name = MailText.singleLine(user.displayName(), MAX_NAME);
        String email = MailText.singleLine(user.email(), 100);
        Map<String, Object> data = new LinkedHashMap<>();
        data.put("nombre", name.isEmpty() ? message("usuario_sin_nombre") : name);
        data.put("tiene_nombre", !name.isEmpty());
        data.put("correo", email);
        data.put("rol", message("rol_" + user.role(), user.role()));
        data.put("fecha", date(user.createdAt()));
        data.put("url", settings.baseUrl() + "/admin/usuarios");
        data.put("preheader", message("usuario_preheader"));
        data.put("eyebrow", message("usuario_eyebrow"));
        data.put("eyebrow_id", "");
        data.put("titulo", message("usuario_titulo"));
        data.put("boton", message("usuario_boton"));
        data.put("pie", message("usuario_pie"));
        String who = name.isEmpty() ? email : name;
        String subject = MailText.subject(message("usuario_asunto").replace("{usuario}", who));
        return new RenderedMail(subject, render("mail/usuario-nuevo.html", data), render("mail/usuario-nuevo.txt",
                data), message("usuario_categoria"), List.of(logo));
    }

    public RenderedMail projectResult(MailProject project) {
        boolean ok = "done".equals(project.status());
        String name = MailText.singleLine(project.name(), MAX_PROJECT);
        if (name.isEmpty()) {
            name = message("proyecto_sin_nombre");
        }
        JsonNode metrics = metrics(project.metricsJson());
        Map<String, Object> data = new LinkedHashMap<>();
        data.put("ok", ok);
        data.put("proyecto", name);
        data.put("origen", message("lenguaje_" + project.sourceLanguage(), project.sourceLanguage()));
        data.put("destino", message("lenguaje_" + project.targetLanguage(), project.targetLanguage()));
        data.put("archivos", number(metrics.path("files").asLong(0)));
        data.put("sentencias", number(metrics.path("statementsTranslated").asLong(0)));
        data.put("sentencias_total", number(metrics.path("statements").asLong(0)));
        data.put("advertencias", number(metrics.path("warnings").asLong(0)));
        data.put("hay_advertencias", metrics.path("warnings").asLong(0) > 0);
        data.put("url", settings.baseUrl() + "/historial/proyectos/" + project.id());
        data.put("preheader", message(ok ? "proyecto_preheader_listo" : "proyecto_preheader_fallido"));
        data.put("eyebrow", message("proyecto_eyebrow"));
        data.put("eyebrow_id", shortId(project.id()));
        data.put("titulo", message(ok ? "proyecto_titulo_listo" : "proyecto_titulo_fallido"));
        data.put("estado", message(ok ? "proyecto_estado_listo" : "proyecto_estado_fallido"));
        data.put("intro", message(ok ? "proyecto_intro_listo" : "proyecto_intro_fallido"));
        data.put("boton", message("proyecto_boton"));
        data.put("pie", message("proyecto_pie"));
        String subject = MailText.subject(message(ok ? "proyecto_asunto_listo" : "proyecto_asunto_fallido")
                .replace("{proyecto}", name));
        return new RenderedMail(subject, render("mail/proyecto.html", data), render("mail/proyecto.txt", data),
                message("proyecto_categoria"), List.of(logo));
    }

    private String render(String id, Map<String, Object> data) {
        Template template = engine.getTemplate(id);
        if (template == null) {
            throw new IllegalStateException("Falta la plantilla " + id);
        }
        Map<String, Object> all = new LinkedHashMap<>(data);
        all.put("logo", LOGO_CID);
        all.put("autor_url", settings.authorUrl());
        all.put("redes", links);
        return template.data("t", theme).data("m", messages).data("d", Collections.unmodifiableMap(all)).render();
    }

    private String message(String key) {
        String value = messages.get(key);
        if (value == null) {
            throw new IllegalStateException("Falta el texto " + key);
        }
        return value;
    }

    private String message(String key, String fallback) {
        return messages.getOrDefault(key, MailText.singleLine(fallback, 30));
    }

    private String date(Instant instant) {
        return DATE.format(instant.atZone(settings.zone())) + " " + message("fecha_zona");
    }

    static String shortId(String id) {
        int dash = id.indexOf('-');
        return dash > 0 && dash < id.length() - 1 ? id.substring(dash + 1) : id;
    }

    private static String number(long value) {
        return NumberFormat.getIntegerInstance(SPANISH).format(value);
    }

    private JsonNode metrics(String json) {
        try {
            return json == null ? mapper.createObjectNode() : mapper.readTree(json);
        } catch (IOException exception) {
            return mapper.createObjectNode();
        }
    }

    static Map<String, String> load(String id) {
        Properties properties = new Properties();
        try (InputStream input = resource(id);
                Reader reader = new InputStreamReader(input, StandardCharsets.UTF_8)) {
            properties.load(reader);
        } catch (IOException exception) {
            throw new IllegalStateException("No se pudo leer " + id, exception);
        }
        Map<String, String> values = new LinkedHashMap<>();
        properties.stringPropertyNames().forEach(key -> values.put(key, properties.getProperty(key)));
        return Collections.unmodifiableMap(values);
    }

    static List<Link> links(String value) {
        List<Link> found = new java.util.ArrayList<>();
        for (String entry : value.split(";")) {
            int split = entry.indexOf('=');
            if (split <= 0) {
                continue;
            }
            String name = MailText.singleLine(entry.substring(0, split), 30);
            String url = entry.substring(split + 1).strip();
            if (!MailText.safeUrl(url)) {
                throw new IllegalStateException("Enlace invalido en autor_redes: " + name);
            }
            found.add(new Link(name, url));
        }
        return List.copyOf(found);
    }

    public static String forBrowser(String html) {
        return html.replace("src=\"" + LOGO_CID + "\"", "src=\"" + LOGO_FILE + "\"");
    }

    public static byte[] logoBytes() {
        return bytes("mail/" + LOGO_FILE);
    }

    static byte[] bytes(String id) {
        try (InputStream input = resource(id)) {
            return input.readAllBytes();
        } catch (IOException exception) {
            throw new IllegalStateException("No se pudo leer " + id, exception);
        }
    }

    static String read(String id) {
        try (InputStream input = resource(id)) {
            return new String(input.readAllBytes(), StandardCharsets.UTF_8);
        } catch (IOException exception) {
            throw new IllegalStateException("No se pudo leer " + id, exception);
        }
    }

    private static InputStream resource(String id) {
        InputStream input = Thread.currentThread().getContextClassLoader().getResourceAsStream(ROOT + id);
        if (input == null) {
            input = MailRenderer.class.getClassLoader().getResourceAsStream(ROOT + id);
        }
        if (input == null) {
            throw new IllegalStateException("No existe " + ROOT + id);
        }
        return input;
    }

    private static final class ClasspathLocator implements TemplateLocator {

        @Override
        public Optional<TemplateLocation> locate(String id) {
            if (!id.startsWith("mail/") || id.contains("..")) {
                return Optional.empty();
            }
            String content = read(id);
            Variant variant = new Variant(SPANISH, id.endsWith(".html") ? Variant.TEXT_HTML : Variant.TEXT_PLAIN,
                    "UTF-8");
            return Optional.of(new TemplateLocation() {
                @Override
                public Reader read() {
                    return new StringReader(content);
                }

                @Override
                public Optional<Variant> getVariant() {
                    return Optional.of(variant);
                }
            });
        }
    }
}
