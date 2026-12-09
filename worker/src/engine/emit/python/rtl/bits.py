def _rtl_wrap(value, width):
    value &= (1 << width) - 1
    return value - (1 << width) if value >> (width - 1) else value


def _rtl_shl(value, count, width):
    return _rtl_wrap(value << (count & (width - 1)), width)


def _rtl_shr(value, count, width):
    return _rtl_wrap((value & ((1 << width) - 1)) >> (count & (width - 1)), width)
