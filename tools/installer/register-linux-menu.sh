#!/bin/sh
# A desktop session can have a different PATH from the shell that installed Hibi.
set -eu
exe=$1
assets=$2
apps=$3
mkdir -p -- "$apps"
entry="$apps/hibi.desktop"
if [ -L "$entry" ] || { [ -e "$entry" ] && ! grep -qxF 'X-Hibi-Managed=true' "$entry"; }; then
    echo "Keeping existing desktop entry: $entry" >&2
    exit 0
fi
tmp=$(mktemp "$apps/.hibi.desktop.XXXXXXXX")
trap 'rm -f -- "$tmp"' EXIT
HIBI_MENU_EXE="$exe" HIBI_MENU_ICON="${4:-$assets}/hibi.png" awk '
function escape(value, quoted,    i, c, out) {
    for (i = 1; i <= length(value); i++) {
        c = substr(value, i, 1)
        if (c == "\\") out = out (quoted ? "\\\\\\\\" : "\\\\")
        else if (quoted && (c == "\"" || c == "$" || c == "`")) out = out "\\\\" c
        else if (quoted && c == "%") out = out "%%"
        else if (c == "\n") out = out "\\n"
        else if (c == "\r") out = out "\\r"
        else if (c == "\t") out = out "\\t"
        else out = out c
    }
    return out
}
/^Exec=/ { print "Exec=/usr/bin/env \"" escape(ENVIRON["HIBI_MENU_EXE"], 1) "\""; next }
/^Icon=/ { print "Icon=" escape(ENVIRON["HIBI_MENU_ICON"], 0); next }
{ print }
END { print "TryExec=" escape(ENVIRON["HIBI_MENU_EXE"], 0); print "X-Hibi-Managed=true" }
' "$assets/hibi.desktop" > "$tmp"
chmod 644 "$tmp"
mv -fT -- "$tmp" "$entry"
