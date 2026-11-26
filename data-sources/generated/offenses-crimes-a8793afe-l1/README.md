# Offenses — Crimes

WorldWideView Rust data-source package for `arcgis.a8793afebbb1.l1`.

ArcGIS FeatureServer layer 'Crimes' from 'Offenses'. City of Bellevue Offenses curated data from 2017 to present.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a8793afebbb14f8482fc20b1e235e44a
- Service: https://services1.arcgis.com/EYzEZbDhXZjURPbP/arcgis/rest/services/Offenses/FeatureServer
- Layer: `Crimes` (`esriGeometryPoint`)
- Owner: `gisdba_cobgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
