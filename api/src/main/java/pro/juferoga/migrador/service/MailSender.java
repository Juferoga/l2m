package pro.juferoga.migrador.service;

import pro.juferoga.migrador.model.RenderedMail;

public interface MailSender {

    String send(String to, RenderedMail mail);

    final class MailSendException extends RuntimeException {

        private final boolean retryable;

        public MailSendException(String message, boolean retryable) {
            super(message);
            this.retryable = retryable;
        }

        public boolean retryable() {
            return retryable;
        }
    }
}
