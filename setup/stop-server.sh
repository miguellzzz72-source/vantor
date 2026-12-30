#!/bin/sh
# Only stop the process launched by this checkout's make target.
set -eu
pidfile=target/vantor-server.pid
[ -f "$pidfile" ] || exit 0
pid=$(cat "$pidfile")
case "$pid" in
    ''|*[!0-9]*|0*|1) echo "Invalid Vantor PID" >&2; exit 1 ;;
esac
if kill -0 "$pid" 2>/dev/null; then
    command=$(ps -p "$pid" -o args=)
    case "$command" in
        "./target/debug/vantor-server --mode "*) kill -TERM "$pid" ;;
        *) echo "PID $pid belongs to another process" >&2; exit 1 ;;
    esac
    for attempt in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15; do
        kill -0 "$pid" 2>/dev/null || break
        sleep 1
    done
    if kill -0 "$pid" 2>/dev/null; then
        echo "Vantor still running after 15 seconds" >&2
        exit 1
    fi
fi
rm -f "$pidfile"
