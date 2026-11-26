# CT Fisheries Stocking Sites — Stocking Locations

WorldWideView Rust data-source package for `arcgis.5619eced6803.l0`.

ArcGIS FeatureServer layer 'Stocking_Locations' from 'CT_Fisheries_Stocking_Sites'. Fish stocking locations around CT, active and inactive. Last updated 20250916, SRD

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5619eced680345c0b92fba4dcca4cc8b
- Service: https://services1.arcgis.com/FjPcSmEFuDYlIdKC/arcgis/rest/services/CT_Fisheries_Stocking_Sites/FeatureServer
- Layer: `Stocking_Locations` (`esriGeometryPoint`)
- Owner: `deepgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
