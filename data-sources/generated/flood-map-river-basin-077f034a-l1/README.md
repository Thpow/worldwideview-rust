# Flood Map — River Basin

WorldWideView Rust data-source package for `arcgis.077f034a0b88.l1`.

ArcGIS FeatureServer layer 'River_Basin' from 'Flood Map'. Flood map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=077f034a0b884a9e9e53d6691c1eadad
- Service: https://services3.arcgis.com/J7ZFXmR8rSmQ3FGf/arcgis/rest/services/Flood_Map/FeatureServer
- Layer: `River_Basin` (`esriGeometryPolygon`)
- Owner: `irrigationgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
