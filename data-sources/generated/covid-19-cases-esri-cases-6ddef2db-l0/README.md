# Covid-19 Cases (Esri) — Cases

WorldWideView Rust data-source package for `arcgis.6ddef2db8063.l0`.

ArcGIS FeatureServer layer 'Cases' from 'Covid-19 Cases (Esri)'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6ddef2db8063485fb586e98120f4ad2a
- Service: https://services1.arcgis.com/0MSEUqKaxRlEPj5g/arcgis/rest/services/ncov_cases_US/FeatureServer
- Layer: `Cases` (`esriGeometryPoint`)
- Owner: `UMB_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
