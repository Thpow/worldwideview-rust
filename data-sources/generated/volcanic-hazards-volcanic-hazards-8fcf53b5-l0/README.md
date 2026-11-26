# Volcanic Hazards

WorldWideView Rust data-source package for `arcgis.8fcf53b561d0.l0`.

ArcGIS FeatureServer layer 'Volcanic Hazards' from 'Volcanic_Hazards'. Polygons showing inundation zones for Case I, II, and III lahars on Mount Rainier, delineated by scientists at the Cascase Volcano Observatory.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8fcf53b561d0419296ee32eea5246bb3
- Service: https://services2.arcgis.com/1UvBaQ5y1ubjUPmd/arcgis/rest/services/Volcanic_Hazards/FeatureServer
- Layer: `Volcanic Hazards` (`esriGeometryPolygon`)
- Owner: `PCWA_OpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
