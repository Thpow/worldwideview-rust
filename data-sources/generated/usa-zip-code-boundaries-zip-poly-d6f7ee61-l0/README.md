# USA ZIP Code Boundaries — zip poly

WorldWideView Rust data-source package for `arcgis.d6f7ee6129e2.l0`.

ArcGIS FeatureServer layer 'zip_poly' from 'USA ZIP Code Boundaries'. U.S. ZIP Code Boundaries provides ZIP Code, postal district name, population, and area for the ZIP Code areas in the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d6f7ee6129e241cc9b6f75978e47128b
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_ZIP_Code_Areas_anaylsis/FeatureServer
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
