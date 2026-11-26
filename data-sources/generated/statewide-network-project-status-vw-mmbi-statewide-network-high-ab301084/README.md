# Statewide Network Project Status vw — MMBI Statewide Network High

WorldWideView Rust data-source package for `arcgis.ab3010840faa.l1`.

ArcGIS FeatureServer layer 'MMBI_Statewide_Network_High' from 'Statewide_Network_Project_Status_vw'. This is the Statewide Middle Mile Broadband Initiative (MMBI) network design for public use. Statewide Network Project Status segments.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab3010840faa4cbea569ee2e2d5858d1
- Service: https://services6.arcgis.com/sAv98EYUZbLCVPW0/arcgis/rest/services/Statewide_Network_Project_Status_vw/FeatureServer
- Layer: `MMBI_Statewide_Network_High` (`esriGeometryPolyline`)
- Owner: `CA_MMBI_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
