package app.migrated;

import java.util.Locale;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Cadenas implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Cadenas.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private String wsNombre = "ANA       ";
        private String wsApellido = "RUIZ      ";
        private String wsSalida = "                    ";
        private String wsCsv = "uno,dos     ";
        private String wsP1 = "      ";
        private String wsP2 = "      ";
        private String l2mTexto = "";
        private int l2mPosicion = 0;
        private int l2mLargo = 0;
        private boolean l2mDesborde = false;
        private String l2mResto = "";

        void run(String... args) {
            l2mTexto = "";
            l2mDesborde = false;
            l2mPosicion = wsNombre.indexOf(" ") + 1;
            if (l2mPosicion > 0) {
                l2mTexto += wsNombre.substring(0, l2mPosicion - 1);
            } else {
                l2mTexto += wsNombre;
            }
            l2mTexto += "-";
            l2mPosicion = wsApellido.indexOf(" ") + 1;
            if (l2mPosicion > 0) {
                l2mTexto += wsApellido.substring(0, l2mPosicion - 1);
            } else {
                l2mTexto += wsApellido;
            }
            l2mLargo = l2mTexto.length();
            if (l2mLargo > 20) {
                l2mLargo = 20;
                l2mDesborde = true;
            }
            wsSalida = l2mTexto.substring(0, l2mLargo) + wsSalida.substring(l2mLargo, l2mLargo + (20 - l2mLargo));
            if (l2mDesborde) {
                logger.info("DESBORDE");
            }
            l2mResto = wsCsv;
            if (l2mResto.length() > 0) {
                l2mPosicion = l2mResto.indexOf(",") + 1;
                if (l2mPosicion > 0) {
                    wsP1 = String.format(Locale.ROOT, "%-6.6s", l2mResto.substring(0, l2mPosicion - 1));
                    l2mResto = l2mResto.substring(l2mPosicion, l2mPosicion + (l2mResto.length() - (l2mPosicion + 1) + 1));
                } else {
                    wsP1 = String.format(Locale.ROOT, "%-6.6s", l2mResto);
                    l2mResto = "";
                }
            }
            if (l2mResto.length() > 0) {
                l2mPosicion = l2mResto.indexOf(",") + 1;
                if (l2mPosicion > 0) {
                    wsP2 = String.format(Locale.ROOT, "%-6.6s", l2mResto.substring(0, l2mPosicion - 1));
                    l2mResto = l2mResto.substring(l2mPosicion, l2mPosicion + (l2mResto.length() - (l2mPosicion + 1) + 1));
                } else {
                    wsP2 = String.format(Locale.ROOT, "%-6.6s", l2mResto);
                    l2mResto = "";
                }
            }
            logger.info("{}|{}|{}", wsSalida, wsP1, wsP2);
        }
    }
}
