package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.time.Instant;
import java.util.List;
import java.util.regex.Pattern;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.model.MailProject;
import pro.juferoga.migrador.model.MailUser;
import pro.juferoga.migrador.model.RenderedMail;

class MailRendererTest {

    private static final String SCRIPT = "<script>alert('x')</script>";
    private static final String BREAKOUT = "\"><img src=x onerror=alert(1)>";
    private static final Pattern REMOTE = Pattern.compile("(?i)(src|background)\\s*=\\s*[\"']?\\s*(https?:)?//");

    private final MailRenderer renderer = new MailRenderer(MailFixtures.settings());

    @Test
    void newUserMailCarriesEveryFieldAndTheAdminLink() {
        RenderedMail mail = renderer.userRegistered(MailFixtures.user());

        assertEquals("Nuevo usuario en Legacy2Modern: Laura Méndez", mail.subject());
        assertEquals("usuario-nuevo", mail.category());
        for (String body : new String[] {mail.html(), mail.text()}) {
            assertTrue(body.contains("Laura Méndez"));
            assertTrue(body.contains("laura.mendez@ejemplo.test"));
            assertTrue(body.contains("Migrador"));
            assertTrue(body.contains("5 de diciembre de 2026"));
            assertTrue(body.contains("https://migrador.ejemplo.test/admin/usuarios"));
        }
    }

    @Test
    void projectMailSummarisesTheReport() {
        RenderedMail mail = renderer.projectResult(MailFixtures.project("done"));

        assertEquals("Tu proyecto Cartera de créditos COOP está listo", mail.subject());
        for (String body : new String[] {mail.html(), mail.text()}) {
            assertTrue(body.contains("Cartera de créditos COOP"));
            assertTrue(body.contains("COBOL"));
            assertTrue(body.contains("Java (Spring Boot)"));
            assertTrue(body.contains("1.178"));
            assertTrue(body.contains("1.180"));
            assertTrue(body.contains("https://migrador.ejemplo.test/historial/proyectos/20261205-7f3a9c2e41b04d1e"));
        }
        assertTrue(mail.text().contains("Archivos: 6"));
        assertTrue(mail.text().contains("Advertencias: 2"));
    }

    @Test
    void failedProjectSaysSoAndSkipsTheFigures() {
        RenderedMail mail = renderer.projectResult(MailFixtures.project("failed"));

        assertEquals("Tu proyecto Cartera de créditos COOP no se pudo migrar", mail.subject());
        assertTrue(mail.html().contains("Fallida"));
        assertFalse(mail.text().contains("Archivos:"));
    }

    @Test
    void hostileUserDataIsEscapedEverywhereInTheHtml() {
        MailUser hostile = new MailUser("evil@ejemplo.test", SCRIPT + BREAKOUT + "\r\nBcc: victima@ejemplo.test",
                "migrador", Instant.parse("2026-12-05T17:42:00Z"));

        RenderedMail mail = renderer.userRegistered(hostile);

        assertFalse(mail.html().contains("<script"));
        assertFalse(mail.html().contains("<img src=x"));
        assertFalse(mail.html().contains("onerror=alert(1)>"));
        assertTrue(mail.html().contains("&lt;script&gt;"));
        assertTrue(mail.html().contains("&quot;&gt;&lt;img src=x onerror=alert(1)&gt;"));
        assertNoLineBreaks(mail.subject());
        assertTrue(mail.subject().contains("Bcc: victima"));
        assertFalse(mail.text().contains("\nBcc:"));
    }

    @Test
    void hostileProjectNameIsSanitisedAndEscaped() {
        MailProject hostile = new MailProject("20261205-7f3a9c2e41b04d1e", "Nómina\r\n" + BREAKOUT + "\u202Etxt.exe",
                "delphi", "rust", "done", "ana@ejemplo.test", "{}");

        RenderedMail mail = renderer.projectResult(hostile);

        assertNoLineBreaks(mail.subject());
        assertFalse(mail.subject().contains("\u202E"));
        assertFalse(mail.html().contains("<img src=x"));
        assertTrue(mail.html().contains("Nómina &quot;&gt;&lt;img"));
        assertTrue(mail.text().contains("Proyecto: Nómina \"><img src=x onerror=alert(1)> txt.exe"));
    }

    @Test
    void htmlFollowsEmailClientConstraints() {
        String html = renderer.projectResult(MailFixtures.project("done")).html();

        assertTrue(html.contains("max-width:600px"));
        assertTrue(html.contains("prefers-color-scheme: dark"));
        assertTrue(html.contains("name=\"color-scheme\" content=\"light dark\""));
        assertTrue(html.contains("role=\"presentation\""));
        assertTrue(html.contains("background-color:#ffffff"));
        assertTrue(html.contains(".l2m-tarjeta { background-color: #14171a !important;"));
        assertFalse(REMOTE.matcher(html).find());
        assertFalse(html.contains("<link"));
        assertFalse(html.contains("{t."));
        assertFalse(html.contains("<!--"));
    }

    @Test
    void longNamesAreTruncated() {
        MailProject project = new MailProject("20261205-7f3a9c2e41b04d1e", "x".repeat(500), "cobol", "go", "done",
                "ana@ejemplo.test", "{}");

        RenderedMail mail = renderer.projectResult(project);

        assertTrue(mail.subject().length() <= MailText.MAX_SUBJECT);
        assertFalse(mail.html().contains("x".repeat(61)));
    }

    @Test
    void everyMailCarriesTheInlineLogoAndTheAuthorSignature() {
        for (RenderedMail mail : List.of(renderer.userRegistered(MailFixtures.user()),
                renderer.projectResult(MailFixtures.project("done")),
                renderer.projectResult(MailFixtures.project("failed")))) {
            assertTrue(mail.html().contains("src=\"cid:l2m-isotipo\""));
            assertTrue(mail.html().contains("alt=\"Legacy2Modern\""));
            assertTrue(mail.html().contains("width=\"24\" height=\"24\""));
            assertEquals(1, mail.images().size());
            assertEquals("l2m-isotipo", mail.images().get(0).contentId());
            assertTrue(mail.images().get(0).content().length > 0);
            for (String body : new String[] {mail.html(), mail.text()}) {
                assertTrue(body.contains("Juan Felipe Rodríguez Galindo"));
                assertTrue(body.contains("@juferoga"));
                assertTrue(body.contains("Cloud Developer"));
                assertTrue(body.contains("https://juferoga.pro/?view=visual"));
                for (String url : List.of("https://www.linkedin.com/in/juferoga/", "https://github.com/Juferoga",
                        "https://gitlab.com/Juferoga", "https://www.youtube.com/@juferoga")) {
                    assertTrue(body.contains(url), url);
                }
            }
            assertTrue(mail.html().contains(">LinkedIn</a> · <a"));
            assertFalse(mail.html().contains("x.com"));
            assertFalse(mail.text().contains("x.com"));
            assertEquals(1, mail.html().split("<img", -1).length - 1);
            assertTrue(MailRenderer.forBrowser(mail.html()).contains("src=\"isotipo@2x.png\""));
        }
    }

    @Test
    void socialLinksMustBePlainHttps() {
        assertEquals(2, MailRenderer.links("A=https://a.test/x;B=https://b.test/@y").size());
        assertThrows(IllegalStateException.class, () -> MailRenderer.links("A=javascript:alert(1)"));
        assertThrows(IllegalStateException.class, () -> MailRenderer.links("A=https://a.test/\"><b>"));
    }

    private static void assertNoLineBreaks(String subject) {
        assertFalse(subject.contains("\r"));
        assertFalse(subject.contains("\n"));
    }
}
