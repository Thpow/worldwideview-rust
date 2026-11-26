# GHCND Stations — Point layer

WorldWideView Rust data-source package for `arcgis.d28fd29ae97b.l0`.

ArcGIS FeatureServer layer 'Point layer' from 'GHCND Stations'. The Global Historical Climatology Network - Daily (GHCN-Daily) dataset addresses the need for historical daily records over global land areas. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d28fd29ae97b4a1286e8d9128c8850e1
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/GHCND_Stations/FeatureServer
- Layer: `Point layer` (`esriGeometryPoint`)
- Owner: `ncei_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
