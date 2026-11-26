# Buoy Locations ViewLayer — Buoy Location

WorldWideView Rust data-source package for `arcgis.5339ed5b0ab3.l0`.

ArcGIS FeatureServer layer 'BuoyLocation' from 'BuoyLocations_ViewLayer'. Lake buoy locations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5339ed5b0ab34150836ee41f96f506d8
- Service: https://services6.arcgis.com/DhymC1m6OR9ucxj7/arcgis/rest/services/BuoyLocations_ViewLayer/FeatureServer
- Layer: `BuoyLocation` (`esriGeometryPoint`)
- Owner: `mgliem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
