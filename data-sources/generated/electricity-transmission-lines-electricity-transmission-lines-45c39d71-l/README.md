# Electricity Transmission Lines

WorldWideView Rust data-source package for `arcgis.45c39d7105ea.l0`.

ArcGIS FeatureServer layer 'Electricity_Transmission_Lines' from 'Electricity Transmission Lines'. The California Energy Commission (CEC) Electric Transmission Line geospatial data layer has been created to display the electric transmission grid in California. When used in association with the CEC Power Plant and CEC Electric Substation geospatial data layers, viewers can analyze the geographic relationships with the electric transmision grids a

- ArcGIS item: https://www.arcgis.com/home/item.html?id=45c39d7105ea450582376ea2a72da80d
- Service: https://services2.arcgis.com/EJBJ6iaHlb2c1Uh1/arcgis/rest/services/Electricity_Transmission_Lines/FeatureServer
- Layer: `Electricity_Transmission_Lines` (`esriGeometryPolyline`)
- Owner: `Mr_McMapper`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
