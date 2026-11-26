# Parking Points — ADA Parking Areas

WorldWideView Rust data-source package for `arcgis.ad2425356fb9.l1`.

ArcGIS FeatureServer layer 'ADA Parking Areas' from 'Parking Points'. NAU Parking Points

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ad2425356fb940678437df4af74aa54e
- Service: https://services3.arcgis.com/mtAmlaFiavB4Nce8/arcgis/rest/services/Parking_Points/FeatureServer
- Layer: `ADA Parking Areas` (`esriGeometryPoint`)
- Owner: `GIS4NAU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
