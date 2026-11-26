# Puyallup Soils

WorldWideView Rust data-source package for `arcgis.0048d461b45a.l0`.

ArcGIS FeatureServer layer 'PuyallupSoils' from 'Puyallup Soils'. This feature layer displays the soils of the United States and associated territories derived from the SSURGO dataset.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0048d461b45a46a78cefb7e54562f31d
- Service: https://services8.arcgis.com/5K6vnOH0GkPyJs6A/arcgis/rest/services/Puyallup_Soils/FeatureServer
- Layer: `PuyallupSoils` (`esriGeometryPolygon`)
- Owner: `SCorwin@PuyallupWA.gov_puyallup`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
