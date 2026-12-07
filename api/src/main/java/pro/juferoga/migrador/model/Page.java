package pro.juferoga.migrador.model;

import java.util.List;
import java.util.function.LongSupplier;

public record Page<T>(List<T> items, long total) {

    public static <T> Page<T> of(List<T> items, int limit, int offset, LongSupplier count) {
        boolean lastPage = items.size() < limit && (offset == 0 || !items.isEmpty());
        return new Page<>(items, lastPage ? (long) offset + items.size() : count.getAsLong());
    }
}
