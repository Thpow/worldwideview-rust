# Regional Economic Development Councils — Redcs

WorldWideView Rust data-source package for `arcgis.96dded24d9fb.l0`.

ArcGIS FeatureServer layer 'REDCs' from 'Regional Economic Development Councils'. This boundary was created by merging counties based on the regions listed on the Regional Economic Development Council's website.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=96dded24d9fb47f990ea1336189e37db
- Service: https://services8.arcgis.com/CsL4l0ex90otnsI9/arcgis/rest/services/Regional_Economic_Development_Councils/FeatureServer
- Layer: `REDCs` (`esriGeometryPolygon`)
- Owner: `NYSOCM_PUB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
