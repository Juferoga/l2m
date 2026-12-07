package app.migrated;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Punteros implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Punteros.class);

    // TODO(legacy2modern): DELPHI-POINTER PNode = ^TNode;
    // TODO(legacy2modern): DELPHI-CLASS TNode = record Value : Integer; Next : PNode; end;
    // TODO(legacy2modern): DELPHI-POINTER Head : PNode;

    private Counter counter;
    private int total;

    @Override
    public void run(String... args) {
        total = 0;
        // TODO(legacy2modern): DELPHI-POINTER New(Head)
        // TODO(legacy2modern): DELPHI-POINTER Head^.Value := 42
        // TODO(legacy2modern): DELPHI-WITH with Head^ do Value := Value + 1
        counter = new Counter();
        counter.increment();
        total++;
        // TODO(legacy2modern): DELPHI-ASM asm nop end
        logger.info("Total: {}", total);
        // TODO(legacy2modern): DELPHI-POINTER Dispose(Head)
    }

    class Counter {
        public int count = 0;

        public final void increment() {
            this.count = this.count + 1;
        }
    }
}
