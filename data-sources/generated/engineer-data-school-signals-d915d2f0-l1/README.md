# Engineer Data — School Signals

WorldWideView Rust data-source package for `arcgis.d915d2f0c415.l1`.

ArcGIS FeatureServer layer 'School Signals' from 'Engineer Data'. EngineerData

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d915d2f0c415456fb0848ad44160f0b4
- Service: https://services3.arcgis.com/3Ukh5HzAdI6WZ3KP/arcgis/rest/services/Engineer_Data/FeatureServer
- Layer: `School Signals` (`esriGeometryPoint`)
- Owner: `Summit_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
