#!/usr/bin/env bash
# PostgreSQL lokal untuk menjalankan `cargo test`.
# Server portabel ini TIDAK dipakai aplikasi (aplikasi memakai Supabase).
# Lokasi: C:/Users/Administrator/pgsql-portable (di luar repo, tidak ikut git).
#
# Pemakaian:
#   ./scripts/pg-lokal.sh start    # nyalakan
#   ./scripts/pg-lokal.sh status   # cek siap/tidak
#   ./scripts/pg-lokal.sh stop     # matikan
#
# Catatan: jangan jalankan postgres.exe langsung dari terminal Administrator —
# PostgreSQL menolak berjalan dengan hak admin. Selalu lewat pg_ctl di script ini.

set -u

PGROOT="C:/Users/Administrator/pgsql-portable"
BIN="$PGROOT/pgsql/bin"
DATA="$PGROOT/data"
LOG="$PGROOT/server.log"
PORT="${PG_PORT:-55432}"

case "${1:-status}" in
  start)
    "$BIN/pg_ctl.exe" -D "$DATA" -l "$LOG" -o "-p $PORT -c listen_addresses=127.0.0.1" -w start
    "$BIN/pg_isready.exe" -h 127.0.0.1 -p "$PORT"
    ;;
  stop)
    "$BIN/pg_ctl.exe" -D "$DATA" -m fast -w stop
    ;;
  status)
    "$BIN/pg_isready.exe" -h 127.0.0.1 -p "$PORT"
    ;;
  *)
    echo "Pakai: $0 {start|stop|status}"
    exit 1
    ;;
esac
