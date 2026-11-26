# Transmission Line

WorldWideView Rust data-source package for `arcgis.aaa6321660eb.l100`.

ArcGIS FeatureServer layer 'Transmission_Line' from 'Transmission_Line'. The California Energy Commission (CEC) Electric Transmission Line geospatial data layer has been created to display the electric transmission grid in California. When used in association with the CEC Power Plant and CEC Electric Substation geospatial data layers, viewers can analyze the geographic relationships with the electric transmision grids a

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aaa6321660eb40bbb55755d5cfb64107
- Service: https://services1.arcgis.com/qDIoVrQGSaQYXp0A/arcgis/rest/services/Transmission_Line/FeatureServer
- Layer: `Transmission_Line` (`esriGeometryPolyline`)
- Owner: `Lauren.Connor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
