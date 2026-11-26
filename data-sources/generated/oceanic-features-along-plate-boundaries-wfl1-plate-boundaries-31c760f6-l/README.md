# Oceanic features along plate boundaries

WorldWideView Rust data-source package for `arcgis.31c760f67378.l0`.

ArcGIS FeatureServer layer 'Plate boundaries' from 'Oceanic features along plate boundaries_WFL1'. This map shows the global distribution of different plate boundaries. The map also visualize the age of seafloor as well as the location oceanic trenches and volcanoes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=31c760f6737841c8a3213b1d221debca
- Service: https://services5.arcgis.com/XqaKEQIgV03geG0E/arcgis/rest/services/Oceanic_features_along_plate_boundaries_WFL1/FeatureServer
- Layer: `Plate boundaries` (`esriGeometryPolyline`)
- Owner: `dorislee7`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
