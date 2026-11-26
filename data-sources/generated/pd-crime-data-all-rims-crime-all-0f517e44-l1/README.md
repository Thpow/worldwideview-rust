# PD Crime Data All — RIMS CRIME ALL

WorldWideView Rust data-source package for `arcgis.0f517e442bef.l1`.

ArcGIS FeatureServer layer 'RIMS_CRIME_ALL' from 'PD_Crime_Data_All'. PD Crime Data for PD transparency app posted on City website.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0f517e442bef4aca81176878accc7b2f
- Service: https://services2.arcgis.com/g26Y0m7OCdjU0ObA/arcgis/rest/services/PD_Crime_Data_All/FeatureServer
- Layer: `RIMS_CRIME_ALL` (`esriGeometryPoint`)
- Owner: `rpierce@cityofsanmateo.org_CityofSanMateo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
