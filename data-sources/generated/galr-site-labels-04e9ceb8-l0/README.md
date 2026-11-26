# galr — Site Labels

WorldWideView Rust data-source package for `arcgis.04e9ceb81ab2.l0`.

ArcGIS FeatureServer layer 'Site Labels' from 'galr'. Little River GA

- ArcGIS item: https://www.arcgis.com/home/item.html?id=04e9ceb81ab249cd92edfc5e76feaf17
- Service: https://services1.arcgis.com/SyUSN23vOoYdfLC8/arcgis/rest/services/galr/FeatureServer
- Layer: `Site Labels` (`esriGeometryPoint`)
- Owner: `ARS_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
