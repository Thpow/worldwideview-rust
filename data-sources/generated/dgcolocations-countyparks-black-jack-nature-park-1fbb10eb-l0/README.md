# DGCO Locations CountyParks — Black Jack Nature Park

WorldWideView Rust data-source package for `arcgis.1fbb10eb03ba.l0`.

ArcGIS FeatureServer layer 'Black Jack Nature Park' from 'DGCOLocations_CountyParks'. Just County Parks. DGCOLocations but each feature is its own layer so that each feature can be isolated via toggling layer visibility

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1fbb10eb03ba43358845bfcfa743ef54
- Service: https://services5.arcgis.com/wb2dkDj6yTkvZmS4/arcgis/rest/services/DGCOLocations_Layers/FeatureServer
- Layer: `Black Jack Nature Park` (`esriGeometryPoint`)
- Owner: `mwiseman_dgco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
