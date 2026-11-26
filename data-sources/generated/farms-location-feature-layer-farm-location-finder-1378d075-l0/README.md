# Farms Location — Farm Location Finder

WorldWideView Rust data-source package for `arcgis.1378d075a279.l0`.

ArcGIS FeatureServer layer 'Farm Location Finder' from 'Farms Location Feature Layer'. A web map for finding municipality within which a particular farms is located

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1378d075a2794f0b850f6374b88ab729
- Service: https://services7.arcgis.com/oeoyTUJC8HEeYsRB/arcgis/rest/services/Map/FeatureServer
- Layer: `Farm Location Finder` (`esriGeometryPolygon`)
- Owner: `khosak`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
