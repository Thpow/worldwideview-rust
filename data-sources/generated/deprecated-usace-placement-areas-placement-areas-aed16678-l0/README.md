# USACE Placement Areas

WorldWideView Rust data-source package for `arcgis.aed16678ea81.l0`.

ArcGIS FeatureServer layer 'Placement Areas' from 'Deprecated_USACE_Placement_Areas'. This service provides the Placement Areas for USACE districts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aed16678ea814ddc8fdb5d96f723d90b
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/USACE_Placement_Areas/FeatureServer
- Layer: `Placement Areas` (`esriGeometryPolygon`)
- Owner: `usace_sam_pbr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
