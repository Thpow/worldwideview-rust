# LINZ NZ Building Outlines: LINZ NZ Building Outlines

WorldWideView Rust data-source package for `arcgis.ef40ae8beaff.l0`.

ArcGIS FeatureServer layer 'LINZ NZ Building Outlines' from 'LINZ NZ Building Outlines'. Provides current outlines of buildings within mainland New Zealand captured from the latest aerial imagery. A building outline is a 2D representation of the roof outline of a building which has been classified from LINZ aerial imagery.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ef40ae8beaff4b6eb43f3c6971b34d1b
- Service: https://services.arcgis.com/xdsHIIxuCWByZiCB/arcgis/rest/services/LINZ_NZ_Building_Outlines/FeatureServer
- Layer: `LINZ NZ Building Outlines` (`esriGeometryPolygon`)
- Owner: `administrator_LINZ`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
