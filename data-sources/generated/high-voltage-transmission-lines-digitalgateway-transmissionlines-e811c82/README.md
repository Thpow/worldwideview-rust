# High-Voltage Transmission Lines — Digital Gateway Transmission Lines

WorldWideView Rust data-source package for `arcgis.e811c8218952.l0`.

ArcGIS FeatureServer layer 'DigitalGateway_TransmissionLines' from 'High-Voltage Transmission Lines'. This layer was created in the Planning Office for analysis of the Data Center Opportunity Zone Overlay District. It shows the high-voltage transmission lines as identified using aerial imagery from 2015 and 2017 with revisions since that time. It is only for the purpose of analysis for this project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e811c821895244809dd1ac61b3427a3d
- Service: https://services2.arcgis.com/0Q7l03Ls62VG0fy4/arcgis/rest/services/DigitalGateway_TransmissionLines/FeatureServer
- Layer: `DigitalGateway_TransmissionLines` (`esriGeometryPolyline`)
- Owner: `jmccleary@pwcgov.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
