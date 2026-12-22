# read by every bash the driver starts (BASH_ENV)
enable -n kill
export KLINE
set -T
trap 'KLINE="${BASH_LINENO[*]} $LINENO"' DEBUG
command_not_found_handle() { printf '{"p":"NOTFOUND","l":"%s","cwd":"","a":["%s"]}\n' "$KLINE" "$1" >>"$KREC"; echo "NOTFOUND $1" >&2; return 127; }
if [ "${OWN:-}" = 1 ]; then knife() { ownknife "$@"; }; readonly -f knife; fi
if [ "${NOBASH:-}" = 1 ]; then bash() { :; }; fi
