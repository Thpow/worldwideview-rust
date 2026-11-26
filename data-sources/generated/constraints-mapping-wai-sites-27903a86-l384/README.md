# Constraints Mapping — Wai Sites

WorldWideView Rust data-source package for `arcgis.27903a865b7e.l384`.

ArcGIS FeatureServer layer 'Wai_Sites' from 'Constraints Mapping'. Constraints Mapping datasets (Toitu and Toiora) for Constraints Viewer clipped to the Kerikeri Waipapa Spatial Plan Study Area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27903a865b7e4a3f9bd7b71294cf7c90
- Service: https://services5.arcgis.com/H4FlrMy6xTBd6Ywx/arcgis/rest/services/Constraints_Mapping/FeatureServer
- Layer: `Wai_Sites` (`esriGeometryPoint`)
- Owner: `Brook.Thomson@fndc.govt.nz_FNDC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
