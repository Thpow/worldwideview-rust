# USA ZIP Code Points — zip usa

WorldWideView Rust data-source package for `arcgis.dc123f738bf8.l0`.

ArcGIS FeatureServer layer 'zip_usa' from 'USA ZIP Code Points'. U.S. ZIP Code Points provides ZIP Code, postal name, type, population, and area for the ZIP Code locations in the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dc123f738bf846779c49db6472f82a4b
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_ZIP_Code_Points_analysis/FeatureServer
- Layer: `zip_usa` (`esriGeometryPoint`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
