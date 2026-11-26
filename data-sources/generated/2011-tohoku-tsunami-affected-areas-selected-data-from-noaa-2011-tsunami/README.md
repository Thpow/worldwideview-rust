# Tsunami Affected Areas (NOAA 2011)

WorldWideView Rust data-source package for `arcgis.178a47cf59a7.l0`.

ArcGIS FeatureServer layer 'Tsunami Affected Areas (NOAA 2011)' from '2011 Tohoku Tsunami Affected Areas (selected data from NOAA 2011)'. This layer shows all the Japanese territories affected by the 2011 Tohoku Earthquake and Tsunami and is an extract from the records on the tsunami by NOAA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=178a47cf59a741bf9400d3184ffa47d0
- Service: https://services5.arcgis.com/XqaKEQIgV03geG0E/arcgis/rest/services/Tsunami_Affected_Areas__NOAA_2011_/FeatureServer
- Layer: `Tsunami Affected Areas (NOAA 2011)` (`esriGeometryPoint`)
- Owner: `GY_admin7`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
