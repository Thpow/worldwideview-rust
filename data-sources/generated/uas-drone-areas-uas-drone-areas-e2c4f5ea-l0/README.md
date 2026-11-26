# UAS Drone Areas

WorldWideView Rust data-source package for `arcgis.e2c4f5ea817d.l0`.

ArcGIS FeatureServer layer 'UAS Drone Areas' from 'UAS Drone Areas'. This layer is used in the UAS Drone Guidance map on https://raleighnc.gov/services/parks/drones-guidelines-raleigh-parks

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e2c4f5ea817d4842b038ba588b451ba7
- Service: https://services.arcgis.com/v400IkDOw1ad7Yad/arcgis/rest/services/UAS_Drone_Areas/FeatureServer
- Layer: `UAS Drone Areas` (`esriGeometryPolygon`)
- Owner: `RaleighPRCR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
