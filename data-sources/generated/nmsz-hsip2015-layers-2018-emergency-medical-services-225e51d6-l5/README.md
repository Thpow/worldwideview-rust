# Emergency Medical Services

WorldWideView Rust data-source package for `arcgis.225e51d69f20.l5`.

ArcGIS FeatureServer layer 'Emergency Medical Services' from 'NMSZ_HSIP2015_Layers_2018'. Hazard Map NRCC Template

- ArcGIS item: https://www.arcgis.com/home/item.html?id=225e51d69f2047b5adedda597bee6de8
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/NMSZ_HSIP2015_Layers_2018/FeatureServer
- Layer: `Emergency Medical Services` (`esriGeometryPoint`)
- Owner: `FEMA_Region7_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
