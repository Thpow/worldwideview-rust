# Evacuation Areas Public Layer — Evacuation Area

WorldWideView Rust data-source package for `arcgis.6d78fcdc883e.l0`.

ArcGIS FeatureServer layer 'Evacuation_Area' from 'Evacuation Areas Public Layer'. Active evacuation areas in Orange County, CA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d78fcdc883e4e349f98632b25ef9e8e
- Service: https://services.arcgis.com/UXmFoWC7yDHcDN5Q/arcgis/rest/services/Evacuation_Areas_Public_Layer/FeatureServer
- Layer: `Evacuation_Area` (`esriGeometryPolygon`)
- Owner: `EOC.User1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
