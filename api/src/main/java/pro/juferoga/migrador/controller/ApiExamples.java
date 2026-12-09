package pro.juferoga.migrador.controller;

final class ApiExamples {

    static final String MIGRATION_REQUEST = "{\"sourceLanguage\":\"cobol\",\"targetLanguage\":\"java\","
            + "\"fileName\":\"VALIDA.cbl\",\"display\":\"logger\","
            + "\"code\":\"       IF AMOUNT > 0\\n           PERFORM APPROVE\\n       END-IF.\"}";

    static final String QUEUED = "{\"id\":\"20261204-1a2b3c4d5e6f7a8b\","
            + "\"createdAt\":\"2026-12-04T15:02:11.204Z\",\"updatedAt\":\"2026-12-04T15:02:11.204Z\","
            + "\"status\":\"queued\","
            + "\"request\":{\"sourceLanguage\":\"cobol\",\"targetLanguage\":\"java\",\"fileName\":\"VALIDA.cbl\","
            + "\"codeSha256\":\"9f2c4e1b7a5d3c8e0f6a2b4d1c7e9a3b5d8f0e2c4a6b8d1f3e5a7c9b0d2f4e6a\",\"lines\":3,\"display\":\"logger\"},"
            + "\"traceId\":\"4bf92f3577b34da6a3ce929d0e0e4736\",\"cacheHit\":false}";

    static final String JOB = "{\"id\":\"20261204-1a2b3c4d5e6f7a8b\","
            + "\"createdAt\":\"2026-12-04T15:02:11.204Z\",\"updatedAt\":\"2026-12-04T15:02:11.233Z\","
            + "\"startedAt\":\"2026-12-04T15:02:11.210Z\",\"finishedAt\":\"2026-12-04T15:02:11.233Z\","
            + "\"status\":\"done\","
            + "\"request\":{\"sourceLanguage\":\"cobol\",\"targetLanguage\":\"java\",\"fileName\":\"VALIDA.cbl\","
            + "\"codeSha256\":\"9f2c4e1b7a5d3c8e0f6a2b4d1c7e9a3b5d8f0e2c4a6b8d1f3e5a7c9b0d2f4e6a\",\"lines\":3,\"display\":\"logger\"},"
            + "\"metrics\":{\"totalMs\":3,\"phasesMs\":{\"lex\":0,\"parse\":1,\"transform\":1,\"generate\":1,"
            + "\"report\":0},\"linesIn\":3,\"linesOut\":3,\"statements\":2,\"statementsTranslated\":2,"
            + "\"rulesApplied\":2,\"warnings\":0,\"coverage\":1.0},"
            + "\"result\":{\"engineVersion\":\"3.5.0\",\"fileName\":\"Valida.java\","
            + "\"code\":\"if (amount > 0) {\\n    approve();\\n}\","
            + "\"report\":{\"rulesApplied\":[{\"id\":\"COBOL-IF\",\"title\":\"IF / ELSE / END-IF a if/else\","
            + "\"count\":1,\"lines\":[1]}],\"warnings\":[],"
            + "\"summary\":\"2 de 2 sentencias traducidas, 2 reglas, 0 advertencias\"}},"
            + "\"traceId\":\"4bf92f3577b34da6a3ce929d0e0e4736\",\"cacheHit\":false}";

    static final String JOB_LIST = "[" + JOB + "]";

    static final String PROJECT = "{\"id\":\"P20261205-1a2b3c4d5e6f7a8b\","
            + "\"createdAt\":\"2026-12-05T10:15:00.120Z\",\"updatedAt\":\"2026-12-05T10:15:00.410Z\","
            + "\"startedAt\":\"2026-12-05T10:15:00.150Z\",\"finishedAt\":\"2026-12-05T10:15:00.410Z\","
            + "\"status\":\"done\","
            + "\"request\":{\"sourceLanguage\":\"cobol\",\"targetLanguage\":\"java\","
            + "\"projectName\":\"cooperativa\",\"files\":6,\"lines\":420,\"display\":\"logger\"},"
            + "\"metrics\":{\"totalMs\":40,\"files\":6,\"linesIn\":420,\"linesOut\":610,\"statements\":180,"
            + "\"statementsTranslated\":178,\"rulesApplied\":14,\"warnings\":2,\"coverage\":0.99},"
            + "\"traceId\":\"0af7651916cd43dd8448eb211c80319c\",\"cacheHit\":false}";

    static final String PROJECT_LIST = "[" + PROJECT + "]";

    static final String REMIGRATE_REQUEST = "{\"targetLanguage\":\"node\"}";

    static final String REMIGRATED = "{\"id\":\"P20261205-9c8b7a6d5e4f3a2b\","
            + "\"createdAt\":\"2026-12-05T11:00:00.300Z\",\"updatedAt\":\"2026-12-05T11:00:00.300Z\","
            + "\"status\":\"queued\","
            + "\"request\":{\"sourceLanguage\":\"cobol\",\"targetLanguage\":\"node\","
            + "\"projectName\":\"cooperativa\",\"files\":6,\"lines\":420,\"display\":\"logger\"},"
            + "\"metrics\":{\"totalMs\":0,\"files\":6,\"linesIn\":420,\"linesOut\":0,\"statements\":0,"
            + "\"statementsTranslated\":0,\"rulesApplied\":0,\"warnings\":0,\"coverage\":0.0},"
            + "\"traceId\":\"0af7651916cd43dd8448eb211c80319c\",\"cacheHit\":false}";

    static final String SAME_TARGET = "{\"error\":\"validation_error\",\"message\":\"La solicitud no es valida\","
            + "\"details\":[\"targetLanguage: el proyecto ya esta en java; elige otro destino\"]}";

    static final String VALIDATION = "{\"error\":\"validation_error\",\"message\":\"La solicitud no es valida\","
            + "\"details\":[\"targetLanguage: debe ser java | node | python | go | rust\"]}";

    static final String NOT_FOUND = "{\"error\":\"not_found\",\"message\":\"No existe la migracion\",\"details\":[]}";

    static final String PROJECT_NOT_FOUND = "{\"error\":\"not_found\",\"message\":\"No existe el proyecto\","
            + "\"details\":[]}";

    static final String UNAUTHENTICATED = "{\"error\":\"unauthenticated\","
            + "\"message\":\"Inicia sesion para usar el API\",\"details\":[]}";

    static final String ME = "{\"user\":\"ana@ejemplo.test\",\"role\":\"migrador\",\"authenticated\":true,"
            + "\"loginRequired\":true,\"displayName\":\"Ana\",\"revealEmails\":false,"
            + "\"journeys\":{\"tour\":{\"key\":\"principal\",\"version\":1,\"status\":\"completed\",\"step\":4}},"
            + "\"surveys\":{\"ces\":{\"due\":true}}}";

    static final String USER = "{\"id\":\"0b8f6c1e-3d2a-4f5b-9c7e-1a2b3c4d5e6f\",\"email\":\"an•••@ej•••.test\","
            + "\"role\":\"migrador\",\"displayName\":\"Ana\",\"createdAt\":\"2026-12-05T10:00:00Z\","
            + "\"lastSeenAt\":\"2026-12-08T09:12:44.120Z\",\"pinned\":false,\"self\":false,"
            + "\"activity\":{\"migrations\":14,\"projects\":2,\"failed\":1,"
            + "\"lastActivityAt\":\"2026-12-08T09:10:02.511Z\"},"
            + "\"tour\":{\"version\":1,\"status\":\"completed\",\"step\":4}}";

    static final String USER_LIST = "[" + USER + "]";

    static final String ROLE_CHANGE = "{\"role\":\"auditor\"}";

    static final String REVEALED = "{\"id\":\"0b8f6c1e-3d2a-4f5b-9c7e-1a2b3c4d5e6f\",\"email\":\"ana@ejemplo.test\"}";

    static final String REVEAL_FORBIDDEN = "{\"error\":\"reveal_forbidden\","
            + "\"message\":\"Solo un admin fijado en ADMIN_EMAILS puede ver el correo completo\",\"details\":[]}";

    static final String USER_NOT_FOUND = "{\"error\":\"not_found\",\"message\":\"No existe el usuario\","
            + "\"details\":[]}";

    static final String JOURNEY_EVENTS = "{\"version\":1,\"events\":[{\"step\":0,\"action\":\"started\"},"
            + "{\"step\":1,\"action\":\"step\"},{\"step\":4,\"action\":\"completed\"}]}";

    static final String JOURNEY_VALIDATION = "{\"error\":\"validation_error\","
            + "\"message\":\"La solicitud no es valida\","
            + "\"details\":[\"events[0].step: debe ser menor que o igual a 50\"]}";

    static final String JOURNEY_NOT_FOUND = "{\"error\":\"not_found\",\"message\":\"No existe el recorrido\","
            + "\"details\":[]}";

    static final String JOURNEY_SUMMARY = "{\"key\":\"principal\",\"version\":1,\"users\":12,\"started\":1,"
            + "\"completed\":6,\"skipped\":2,"
            + "\"steps\":[{\"step\":0,\"reached\":9},{\"step\":1,\"reached\":8},{\"step\":2,\"reached\":7},"
            + "{\"step\":3,\"reached\":7},{\"step\":4,\"reached\":6}],"
            + "\"activation\":[{\"group\":\"completed\",\"users\":6,\"withSuccess\":5},"
            + "{\"group\":\"skipped\",\"users\":2,\"withSuccess\":1},"
            + "{\"group\":\"started\",\"users\":1,\"withSuccess\":0},"
            + "{\"group\":\"none\",\"users\":3,\"withSuccess\":0}]}";

    static final String SURVEY_ANSWER = "{\"version\":1,\"outcome\":\"answered\",\"score\":6,"
            + "\"comment\":\"El reporte me dijo qué revisar\",\"jobId\":\"20261204-1a2b3c4d5e6f7a8b\"}";

    static final String SURVEY_DISMISS = "{\"version\":1,\"outcome\":\"dismissed\","
            + "\"projectId\":\"P20261205-1a2b3c4d5e6f7a8b\"}";

    static final String SURVEY_VALIDATION = "{\"error\":\"validation_error\","
            + "\"message\":\"La solicitud no es valida\",\"details\":[\"score: es obligatorio con answered\"]}";

    static final String SURVEY_TARGET_NOT_FOUND = "{\"error\":\"survey_target_not_found\","
            + "\"message\":\"No existe la migracion o el proyecto\",\"details\":[]}";

    static final String SURVEY_NOT_DUE = "{\"error\":\"survey_not_due\","
            + "\"message\":\"La encuesta ya se ofrecio en los ultimos 30 dias\",\"details\":[]}";

    static final String SURVEY_TARGET_NOT_DONE = "{\"error\":\"survey_target_not_done\","
            + "\"message\":\"La migracion aun no termina con exito\",\"details\":[]}";

    static final String SURVEY_SUMMARY = "{\"version\":1,\"responses\":12,\"dismissed\":4,\"score\":5.6,"
            + "\"easy\":0.75,\"distribution\":[0,1,0,2,1,4,4],"
            + "\"pairs\":[{\"source\":\"cobol\",\"target\":\"java\",\"responses\":7,\"score\":5.9}],"
            + "\"comments\":[{\"on\":\"2026-12-08\",\"score\":3,\"text\":\"Me costó encontrar el reporte\"}]}";

    static final String SURVEY_FEW = "{\"version\":1,\"responses\":3,\"dismissed\":1,\"score\":null,"
            + "\"easy\":null,\"distribution\":null,\"pairs\":[],\"comments\":[]}";

    static final String RULES = "{\"engineVersion\":\"3.5.0\","
            + "\"rules\":[{\"id\":\"COBOL-IF\",\"sourceLanguage\":\"cobol\","
            + "\"title\":\"IF / ELSE / END-IF a if/else\","
            + "\"description\":\"Condicionales con ELSE opcional y END-IF\","
            + "\"example\":{\"legacy\":\"IF AMOUNT > 0 PERFORM APPROVE END-IF.\","
            + "\"java\":\"if (amount > 0) { approve(); }\",\"node\":\"if (amount > 0) { approve(); }\","
            + "\"python\":\"if amount > 0:\\n    approve()\",\"go\":\"if amount > 0 { approve() }\","
            + "\"rust\":\"if amount > 0 { approve(); }\"}}],"
            + "\"warnings\":[{\"code\":\"COBOL-GOTO\",\"sourceLanguage\":\"cobol\","
            + "\"message\":\"GO TO no tiene equivalente directo; se dejó como comentario TODO\"}]}";

    private ApiExamples() {
    }
}
