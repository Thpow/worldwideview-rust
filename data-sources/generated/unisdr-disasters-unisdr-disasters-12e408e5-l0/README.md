# Unisdr Disasters

WorldWideView Rust data-source package for `arcgis.12e408e52f6b.l0`.

ArcGIS FeatureServer layer 'UNISDR_Disasters' from 'UNISDR Disasters'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=12e408e52f6b4b6d8dc78e574a3fef6e
- Service: https://services3.arcgis.com/7pxWboj3YvCWYdcm/arcgis/rest/services/UNISDR_Disasters/FeatureServer
- Layer: `UNISDR_Disasters` (`esriGeometryPoint`)
- Owner: `apfister_sdg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
