# General Information Map — Settlement Area

WorldWideView Rust data-source package for `arcgis.58c02c21562b.l0`.

ArcGIS FeatureServer layer 'Settlement Area' from 'General Information Map'. General Information Map used for CV services until sync'd data is ready

- ArcGIS item: https://www.arcgis.com/home/item.html?id=58c02c21562b400b83c11100eac5e370
- Service: https://services1.arcgis.com/BlSm9A1poQIGIz9S/arcgis/rest/services/General_Information_Map/FeatureServer
- Layer: `Settlement Area` (`esriGeometryPoint`)
- Owner: `tarag`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
