# COVID-19 Global (Esri) — Deaths

WorldWideView Rust data-source package for `arcgis.da72b539360a.l0`.

ArcGIS FeatureServer layer 'Deaths' from 'COVID-19 Global (Esri)'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=da72b539360a40b696e5d97aae5d3029
- Service: https://services1.arcgis.com/0MSEUqKaxRlEPj5g/arcgis/rest/services/ncov_cases2_v1/FeatureServer
- Layer: `Deaths` (`esriGeometryPoint`)
- Owner: `UMB_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
