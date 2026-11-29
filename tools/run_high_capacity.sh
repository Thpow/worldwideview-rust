#!/usr/bin/env bash
# High-capacity local run mode for the expanded WorldWideView catalog.
#
# Instead of polling/rendering the full curated catalog, this starts a small
# seed set and lets additional sources be activated on demand in the browser.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

export WWV_ENABLE_LIVE_INGEST="${WWV_ENABLE_LIVE_INGEST:-true}"
if [[ -z "${DATABASE_URL:-}" && -z "${WWV_ALLOW_UNAUTHENTICATED_LOCAL+x}" ]]; then
  # The high-capacity launcher is a local loopback run mode. Without a database
  # there is no account system to authenticate against, so opt loopback-only
  # invocations into local unauthenticated access rather than stranding login.
  case "${WWV_BIND:-127.0.0.1:8080}" in
    127.*|localhost:*|"[::1]"*) export WWV_ALLOW_UNAUTHENTICATED_LOCAL=true ;;
    *) export WWV_ALLOW_UNAUTHENTICATED_LOCAL=false ;;
  esac
fi
export WWV_DATA_SOURCE_PROFILE="${WWV_DATA_SOURCE_PROFILE:-on-demand}"
if [[ -z "${WWV_ENABLED_SOURCES+x}" ]]; then
  export WWV_ENABLED_SOURCES="earth.gdelt-global-news-events,earth.nasa-eonet-events,earth.noaa-space-weather-alerts,earth.reliefweb-humanitarian-updates,earth.sec-edgar-latest-filings,earth.fred-dgs10,earth.fred-unrate,earth.fred-cpiaucsl,earth.fred-vixcls,earth.fred-dcoilwtico,earth.opensky-aircraft"
fi
export WWV_INGEST_CONCURRENCY="${WWV_INGEST_CONCURRENCY:-16}"
export WWV_STREAM_INITIAL_ENTITY_CAP="${WWV_STREAM_INITIAL_ENTITY_CAP:-250}"
export WWV_DEFAULT_LAYER_ENTITY_BUDGET="${WWV_DEFAULT_LAYER_ENTITY_BUDGET:-500}"
export WWV_STREAM_LAYER_ENTITY_CAP="${WWV_STREAM_LAYER_ENTITY_CAP:-500}"
export WWV_COMPACT_MANIFEST_CATALOG="${WWV_COMPACT_MANIFEST_CATALOG:-true}"
export WWV_AUTO_ENABLE_ACTIVE_SOURCE_LIMIT="${WWV_AUTO_ENABLE_ACTIVE_SOURCE_LIMIT:-50}"

cat <<'MSG'
Starting WorldWideView in high-capacity mode.
Open http://localhost:8080 and use the data-source catalog search to activate more layers on demand.
Set WWV_ENABLED_SOURCES to override the small starter set.
When DATABASE_URL is unset this launcher enables unauthenticated local access; do not expose that instance beyond loopback.
MSG

exec cargo run --release -p wwv-server
