# Military Areas

WorldWideView Rust data-source package for `arcgis.c7d7ef58799c.l0`.

ArcGIS FeatureServer layer 'MilitaryAreas' from 'Military Areas'. Polygons that display the Department of Defense sea areas including the sea area name, the airspace it resides in, and the type of employment of the DND exercise area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c7d7ef58799c47df82c57c5c42936e6e
- Service: https://services8.arcgis.com/ag0PQXb0mBxAuSZw/arcgis/rest/services/MilitaryAreas/FeatureServer
- Layer: `MilitaryAreas` (`esriGeometryPolygon`)
- Owner: `seasketchuser1_mappocean`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
