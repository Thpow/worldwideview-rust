# Flood Hazard Areas - 1% Annual Chance — STL 0.2%Annual Chance

WorldWideView Rust data-source package for `arcgis.2082093545ed.l2`.

ArcGIS FeatureServer layer 'STL_0.2%AnnualChance' from 'Flood Hazard Areas - 1% Annual Chance'. Flood Hazard Areas with 1% Annual Chance of flooding in St. Louis County, Missouri.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2082093545ed4f9589236a5ce9bcc36c
- Service: https://services2.arcgis.com/w657bnjzrjguNyOy/arcgis/rest/services/FEMA_Annual_Hazard/FeatureServer
- Layer: `STL_0.2%AnnualChance` (`esriGeometryPolygon`)
- Owner: `GISServiceCenter`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
