# Singapore Floods — Topography

WorldWideView Rust data-source package for `arcgis.7174768e6333.l15`.

ArcGIS FeatureServer layer 'Topography' from 'Singapore Floods_WFL1'. This map shows the various flooding events in Singapore in 1970s and in 2014.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7174768e633349edae10540d9b168c61
- Service: https://services5.arcgis.com/XqaKEQIgV03geG0E/arcgis/rest/services/Singapore_Floods_WFL1/FeatureServer
- Layer: `Topography` (`esriGeometryPolyline`)
- Owner: `mohamed_osman_rahamat`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
