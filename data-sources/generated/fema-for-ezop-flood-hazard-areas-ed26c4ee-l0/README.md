# FEMA for EZOP — Flood Hazard Areas

WorldWideView Rust data-source package for `arcgis.ed26c4ee17a9.l0`.

ArcGIS FeatureServer layer 'Flood Hazard Areas' from 'FEMA for EZOP'. FEMA Flood Hazard Data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ed26c4ee17a945ff8896efaf00984e41
- Service: https://services.arcgis.com/aA3snZwJfFkVyDuP/arcgis/rest/services/FEMAforEZOP/FeatureServer
- Layer: `Flood Hazard Areas` (`esriGeometryPolygon`)
- Owner: `County_Of_San_Bernardino`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
