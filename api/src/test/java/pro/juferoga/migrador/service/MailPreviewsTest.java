package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertTrue;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import org.junit.jupiter.api.Assumptions;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.model.RenderedMail;

class MailPreviewsTest {

    @Test
    void writesPreviewsWhenAsked() throws Exception {
        String target = System.getProperty("mail.previews");
        Assumptions.assumeTrue(target != null && !target.isBlank(), "-Dmail.previews no definido");
        MailRenderer renderer = new MailRenderer(MailFixtures.settings());
        Path dir = Path.of(target);
        Files.createDirectories(dir);
        Map<String, RenderedMail> mails = Map.of(
                "usuario-nuevo", renderer.userRegistered(MailFixtures.user()),
                "proyecto-listo", renderer.projectResult(MailFixtures.project("done")),
                "proyecto-fallido", renderer.projectResult(MailFixtures.project("failed")));
        Files.write(dir.resolve(MailRenderer.LOGO_FILE), MailRenderer.logoBytes());
        for (Map.Entry<String, RenderedMail> mail : mails.entrySet()) {
            Files.writeString(dir.resolve(mail.getKey() + ".html"), MailRenderer.forBrowser(mail.getValue().html()));
            Files.writeString(dir.resolve(mail.getKey() + ".txt"),
                    "Asunto: " + mail.getValue().subject() + "\n\n" + mail.getValue().text());
            assertTrue(Files.size(dir.resolve(mail.getKey() + ".html")) > 0);
        }
    }
}
