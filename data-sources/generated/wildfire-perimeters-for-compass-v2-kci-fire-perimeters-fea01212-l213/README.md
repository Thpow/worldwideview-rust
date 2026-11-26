# Wildfire Perimeters for Compass — KCI fire perimeters

WorldWideView Rust data-source package for `arcgis.fea012121fa4.l213`.

ArcGIS FeatureServer layer 'KCI_fire_perimeters' from 'Wildfire Perimeters for Compass V2'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fea012121fa44232af67e9efa2261a22
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Wildfire_Perimeters_for_Compass_V2/FeatureServer
- Layer: `KCI_fire_perimeters` (`esriGeometryPolygon`)
- Owner: `eszter.collier_ODFW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
