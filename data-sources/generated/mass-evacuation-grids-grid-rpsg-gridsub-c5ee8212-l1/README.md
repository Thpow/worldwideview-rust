# Mass Evacuation Grids — GRID RPSG Gridsub

WorldWideView Rust data-source package for `arcgis.c5ee82122fbc.l1`.

ArcGIS FeatureServer layer 'GRID_RPSG_GRIDSUB' from 'Mass Evacuation Grids'. This is a collection of all four grid systems for use in mass evacuations. The Grid layer is the Regional Public Safety Geodatabase's (RPSG) Public Safety Grid. It was created to be published the Public Safety Mapbook and accompanying web mapping applications which is provided to public safety and emergency management agencies for use in the field 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c5ee82122fbc41d8871437ba6f1184b2
- Service: https://services5.arcgis.com/EeRNCexo1mXql7pt/arcgis/rest/services/Mass_Evacuation_Grids/FeatureServer
- Layer: `GRID_RPSG_GRIDSUB` (`esriGeometryPolygon`)
- Owner: `NCDJPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
