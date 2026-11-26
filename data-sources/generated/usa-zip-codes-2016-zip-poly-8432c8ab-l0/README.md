# USA ZIP Codes (2016) — zip poly

WorldWideView Rust data-source package for `arcgis.8432c8ab4cea.l0`.

ArcGIS FeatureServer layer 'zip_poly' from 'USA ZIP Codes (2016)'. This layer presents five-digit ZIP Code areas used by the U.S. Postal Service to deliver mail more effectively.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8432c8ab4cea42bebfc1c0a84ffe9878
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_ZIP_Codes_2016/FeatureServer
- Layer: `zip_poly` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
