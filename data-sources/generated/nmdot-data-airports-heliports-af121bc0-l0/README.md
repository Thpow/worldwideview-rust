# NMDOT Data — Airports & Heliports

WorldWideView Rust data-source package for `arcgis.af121bc004c7.l0`.

ArcGIS FeatureServer layer 'Airports & Heliports' from 'NMDOT Data'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=af121bc004c748cb9502b8d7fcc5e66c
- Service: https://services.arcgis.com/sVgeksekL9PhyHFP/arcgis/rest/services/NMDOT_Data/FeatureServer
- Layer: `Airports & Heliports` (`esriGeometryPoint`)
- Owner: `audra.payne_Woolpert`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
