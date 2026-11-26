# Gisgcmp — Streets

WorldWideView Rust data-source package for `arcgis.31b5650b1201.l2`.

ArcGIS FeatureServer layer 'Streets' from 'GISGCMP'. Great 1st edition

- ArcGIS item: https://www.arcgis.com/home/item.html?id=31b5650b120142958fad2a9792649d95
- Service: https://services2.arcgis.com/FPJlJZYRsD8OhCWA/arcgis/rest/services/GISGCMP/FeatureServer
- Layer: `Streets` (`esriGeometryPolyline`)
- Owner: `matthew.santos_GovGuamGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
