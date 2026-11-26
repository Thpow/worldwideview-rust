# operational wind — operational onshore wind

WorldWideView Rust data-source package for `arcgis.4d45430b79fe.l0`.

ArcGIS FeatureServer layer 'operational_onshore_wind' from 'operational_wind'. Operational onshore wind farms in Wales

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4d45430b79fe4f749a7ed2f1f35e4cfe
- Service: https://services1.arcgis.com/FQMgDfaSplXrXkUI/arcgis/rest/services/operational_wind/FeatureServer
- Layer: `operational_onshore_wind` (`esriGeometryPoint`)
- Owner: `student.UWE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
