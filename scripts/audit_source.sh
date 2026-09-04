#!/usr/bin/env bash
set -euo pipefail

status=0

check_pattern() {
    local pattern="$1"
    local message="$2"

    if rg --line-number "$pattern" src; then
        printf '%s\n' "$message" >&2
        status=1
    fi
}

check_pattern 'unsafe([[:space:]]|\{)' 'error: unsafe code is forbidden under src/'
check_pattern '(^|[^[:alnum:]_])async([^[:alnum:]_]|$)' 'error: async code is forbidden under src/'
check_pattern '\.unwrap\(' 'error: unwrap() is forbidden under src/'
check_pattern '\.expect\(' 'error: expect() is forbidden under src/'
check_pattern 'todo!\(' 'error: todo!() is forbidden under src/'
check_pattern 'unimplemented!\(' 'error: unimplemented!() is forbidden under src/'
check_pattern 'rusqlite|libsqlite3_sys|libsqlite3-sys' 'error: SQLite engine dependencies are forbidden under src/'

exit "$status"
