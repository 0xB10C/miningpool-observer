#!/usr/bin/env bash
# Starts (or stops) a throwaway PostgreSQL cluster for the database
# integration tests and prints the connection URL to export.
#
#   out=$(contrib/test-db.sh start) && eval "$out"   # sets TEST_DATABASE_URL
#   cargo test --all-features
#   contrib/test-db.sh stop
#
# Don't use `eval "$(contrib/test-db.sh start)"`: if the start fails, the eval
# still succeeds and the database tests are silently skipped.
#
# The cluster uses trust authentication and listens on 127.0.0.1, so while it
# runs any local user can connect to it as superuser. Only use it for tests.
#
# Needs initdb, pg_ctl, and psql in PATH (e.g. `nix-shell -p postgresql`).
set -euo pipefail

PORT="${TEST_DB_PORT:-54329}"
DIR="${TEST_DB_DIR:-/tmp/mpo-test-db-$(id -u)}"
DATA="$DIR/data"
URL="postgres://postgres@127.0.0.1:$PORT/mpo_test"

fail() {
  echo "test-db.sh: $1" >&2
  if [ -n "${2:-}" ] && [ -f "$2" ]; then
    echo "--- last lines of $2 ---" >&2
    tail -n 20 "$2" >&2
  fi
  exit 1
}

case "${1:-}" in
  start)
    mkdir -p "$DIR"
    DIR="$(cd "$DIR" && pwd)"
    DATA="$DIR/data"
    if [ ! -f "$DATA/PG_VERSION" ]; then
      initdb -D "$DATA" -U postgres --auth=trust >"$DIR/initdb.log" 2>&1 ||
        fail "initdb failed for $DATA" "$DIR/initdb.log"
    fi
    if pg_ctl -D "$DATA" status >/dev/null 2>&1; then
      # Line 4 of postmaster.pid is the port the running cluster listens on.
      running_port="$(sed -n 4p "$DATA/postmaster.pid" 2>/dev/null || true)"
      if [ -n "$running_port" ] && [ "$running_port" != "$PORT" ]; then
        fail "the cluster in $DATA already runs on port $running_port, not $PORT; stop it first or set TEST_DB_PORT=$running_port"
      fi
    else
      # Only TCP is used, so the Unix socket is turned off.
      pg_ctl -D "$DATA" -l "$DIR/postgres.log" \
        -o "-p $PORT -c listen_addresses=127.0.0.1 -c unix_socket_directories='' -c fsync=off" \
        start >/dev/null 2>&1 ||
        fail "could not start the cluster in $DATA on port $PORT" "$DIR/postgres.log"
    fi
    ready=
    for _ in $(seq 1 30); do
      if psql -h 127.0.0.1 -p "$PORT" -U postgres -c 'select 1' >/dev/null 2>&1; then
        ready=1
        break
      fi
      sleep 0.5
    done
    if [ -z "$ready" ]; then
      fail "the cluster in $DATA does not accept connections on 127.0.0.1:$PORT" "$DIR/postgres.log"
    fi
    psql -h 127.0.0.1 -p "$PORT" -U postgres -tAc \
      "select 1 from pg_database where datname = 'mpo_test'" | grep -q 1 ||
      psql -h 127.0.0.1 -p "$PORT" -U postgres -c 'create database mpo_test' >/dev/null
    echo "export TEST_DATABASE_URL=$URL"
    ;;
  stop)
    pg_ctl -D "$DATA" stop >/dev/null 2>&1 || true
    ;;
  destroy)
    pg_ctl -D "$DATA" stop >/dev/null 2>&1 || true
    rm -rf "$DIR"
    ;;
  *)
    echo "usage: $0 start|stop|destroy" >&2
    exit 1
    ;;
esac
