# Fire Hazard Severity (Deprecated): CA_FRAP_BND_FIRE_HAZARD_SEVERITY_ZONE

WorldWideView Rust data-source package for `arcgis.1d227635f044.l0`.

ArcGIS FeatureServer layer 'CA_FRAP_BND_FIRE_HAZARD_SEVERITY_ZONE' from 'Fire Hazard Severity (Deprecated)'. Fire Hazard Severity Zones within Sonoma County as designated by CAL FIRE. Downloaded December 2022 from FRAP GIS Data Download: https://frap.fire.ca.gov/mapping/gis-data/ (Version c49fhszl06_1). Original version adopted by CAL FIRE on November 7, 2007.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1d227635f0444754a6a2358ab4d99c12
- Service: https://services1.arcgis.com/P5Mv5GY5S66M8Z1Q/arcgis/rest/services/Fire_Hazard_Severity/FeatureServer
- Layer: `CA_FRAP_BND_FIRE_HAZARD_SEVERITY_ZONE` (`esriGeometryPolygon`)
- Owner: `sc_prmdgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
