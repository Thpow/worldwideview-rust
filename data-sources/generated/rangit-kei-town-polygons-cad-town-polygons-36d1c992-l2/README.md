# Rangitīkei Town Polygons — CAD town polygons

WorldWideView Rust data-source package for `arcgis.36d1c992c296.l2`.

ArcGIS FeatureServer layer 'CAD_town_polygons' from 'Rangitīkei Town Polygons'. Polygons of the townships throughout Rangitīkei District.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=36d1c992c29643c19537cc9c6b73ad71
- Service: https://services8.arcgis.com/rH83DoI7Xdq2nG28/arcgis/rest/services/Rangitikei_Town_Polygons/FeatureServer
- Layer: `CAD_town_polygons` (`esriGeometryPolygon`)
- Owner: `rdc.publisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
