function _rtlReplace(text, from, to, all) {
    if (from === "") {
        return text;
    }
    return all ? text.split(from).join(to) : text.replace(from, () => to);
}