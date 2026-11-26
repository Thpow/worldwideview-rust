# Raleigh Park Paths: ParkPaths

WorldWideView Rust data-source package for `arcgis.5e9618c8f386.l0`.

ArcGIS FeatureServer layer 'ParkPaths' from 'Raleigh Park Paths'. Park path and trail segments for City of Raleigh parks, including access, surface, width, and route attributes across Raleigh parks.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5e9618c8f386434689ee1cbcf1843a06
- Service: https://services.arcgis.com/v400IkDOw1ad7Yad/arcgis/rest/services/Raleigh_Park_Paths_(Public)/FeatureServer
- Layer: `ParkPaths` (`esriGeometryPolyline`)
- Owner: `RaleighPRCR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
