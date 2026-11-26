# Hospitals: Hospitals

WorldWideView Rust data-source package for `arcgis.4cc251173b09.l0`.

ArcGIS FeatureServer layer 'Hospitals' from 'Hospitals'. A feature layer used to store the location of hospitals and healthcare facilities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4cc251173b094558bf2996df28df5b57
- Service: https://services1.arcgis.com/NUSHso3rgWERZOFF/arcgis/rest/services/Hospitals/FeatureServer
- Layer: `Hospitals` (`esriGeometryPoint`)
- Owner: `eedwards`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
