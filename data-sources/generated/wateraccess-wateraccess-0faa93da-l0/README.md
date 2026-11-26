# WaterAccess

WorldWideView Rust data-source package for `arcgis.0faa93dabd56.l0`.

ArcGIS FeatureServer layer 'WaterAccess' from 'WaterAccess'. The Water Access layer designates power-boat, canoe and kayak launch locations throughout Sarasota County parks and natural areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0faa93dabd56429084578435887c3e30
- Service: https://ags3.scgov.net/server/rest/services/Hosted/WaterAccess/FeatureServer
- Layer: `WaterAccess` (`esriGeometryPoint`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
