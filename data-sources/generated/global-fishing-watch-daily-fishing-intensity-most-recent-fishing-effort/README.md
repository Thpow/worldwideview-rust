# Global Fishing Watch - Daily Fishing Intensity (Most Recent) — fishing effort hours daily most

WorldWideView Rust data-source package for `arcgis.ef46a8f7caed.l0`.

ArcGIS FeatureServer layer 'fishing_effort_hours_daily_most_recent' from 'Global Fishing Watch - Daily Fishing Intensity (Most Recent)'. Global Fishing Watch - Daily Fishing Intensity (Most Recent) from the last 10 days. There is a 72 hour latency on the data so a 10-day record is maintained to provide a full week's worth of fishing intensity records.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ef46a8f7caed45eaa6804d50bf3b117b
- Service: https://services7.arcgis.com/rUSNqhFNeFnLs98e/arcgis/rest/services/gfw_fishing_effort_daily_most_recent/FeatureServer
- Layer: `fishing_effort_hours_daily_most_recent` (`esriGeometryPoint`)
- Owner: `Global_Fishing_Watch`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
