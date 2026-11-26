# Rangitīkei Town Labels — CAD town polygons

WorldWideView Rust data-source package for `arcgis.25bb58fedbd6.l2`.

ArcGIS FeatureServer layer 'CAD_town_polygons' from 'Rangitīkei Town Labels'. Labels for the townships throughout Rangitīkei District.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25bb58fedbd6446680a24e84b486f903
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
