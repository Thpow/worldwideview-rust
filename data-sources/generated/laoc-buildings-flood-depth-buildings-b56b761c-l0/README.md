# LAOC buildings flood depth — Buildings

WorldWideView Rust data-source package for `arcgis.b56b761cf45c.l0`.

ArcGIS FeatureServer layer 'Buildings' from 'LAOC_buildings_flood_depth'. Los Angeles & Orange County building footprints with minimum and mean flood depth for the 100 yr composite flood hazard and neighborhood disadvantage weighted flood hazard. Flood drivers considered include precipitation, streamflow, and ocean tide.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b56b761cf45c4526ac6e580a7fd4b36b
- Service: https://services2.arcgis.com/zzN1kKcv4jyJtkCg/arcgis/rest/services/LAOC_buildings_flood_depth/FeatureServer
- Layer: `Buildings` (`esriGeometryPolygon`)
- Owner: `jschubert`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
