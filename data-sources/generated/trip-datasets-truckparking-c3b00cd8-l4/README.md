# TRIP Datasets — Truck Parking

WorldWideView Rust data-source package for `arcgis.c3b00cd84b7c.l4`.

ArcGIS FeatureServer layer 'TruckParking' from 'TRIP Datasets'. Datasets used in theThrive Regional Infrastructure Portal (TRIP)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c3b00cd84b7c47d29f3b3bc826a16f35
- Service: https://services2.arcgis.com/I9cUOJUZvdGAJncI/arcgis/rest/services/GCFHData/FeatureServer
- Layer: `TruckParking` (`esriGeometryPoint`)
- Owner: `tgiarrusso`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
