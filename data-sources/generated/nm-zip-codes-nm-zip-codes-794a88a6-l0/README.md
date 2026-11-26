# NM Zip Codes

WorldWideView Rust data-source package for `arcgis.794a88a6c6e3.l0`.

ArcGIS FeatureServer layer 'NM_Zip_Codes' from 'NM_Zip_Codes'. COVID19 cases by Zip Code.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=794a88a6c6e340e99efb4dadfde519e9
- Service: https://services.arcgis.com/hOpd7wfnKm16p9D9/arcgis/rest/services/NM_Zip_Codes/FeatureServer
- Layer: `NM_Zip_Codes` (`esriGeometryPolygon`)
- Owner: `nmdot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
