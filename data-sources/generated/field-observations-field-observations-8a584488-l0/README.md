# Field Observations

WorldWideView Rust data-source package for `arcgis.8a5844881aaf.l0`.

ArcGIS FeatureServer layer 'Field Observations' from 'Field Observations'. The location of field observations conducted by law enforcement officers during protests.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8a5844881aaf4e80bfedfea0fd459580
- Service: https://services1.arcgis.com/fGahaSQSAcHXfi8G/arcgis/rest/services/Field_Observations/FeatureServer
- Layer: `Field Observations` (`esriGeometryPoint`)
- Owner: `AdminModelLE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
