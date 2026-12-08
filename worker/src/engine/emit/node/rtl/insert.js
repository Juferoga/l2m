function _rtlInsert(piece, text, at) {
    const cut = Math.min(Math.max(at, 1), text.length + 1) - 1;
    return text.slice(0, cut) + piece + text.slice(cut);
}