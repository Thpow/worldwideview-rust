# Chicken Pastures

WorldWideView Rust data-source package for `arcgis.ab28ffa0f65f.l0`.

ArcGIS FeatureServer layer 'Chicken Pastures' from 'Chicken Pastures'. Layer to host chicken pasture polygons for Collector input by the Livestock Team.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab28ffa0f65f4d098b7b7563b1420acc
- Service: https://services5.arcgis.com/m2G1HX6mtf0Iwoos/arcgis/rest/services/Chicken_Pastures/FeatureServer
- Layer: `Chicken Pastures` (`esriGeometryPolygon`)
- Owner: `elijahg@stonebarnscenter.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
