# Correctional Institutions

WorldWideView Rust data-source package for `arcgis.dee5c8698318.l0`.

ArcGIS FeatureServer layer 'CorrectionalInstitutions' from 'Correctional Institutions'. Homeland Security Infrastructure Program - Oregon Correctional Institutions 2009 https://ftp.gis.oregon.gov/framework/Preparedness/HSIP_CI.zip

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dee5c86983184762aaa1ba2a9a4a84aa
- Service: https://services8.arcgis.com/8PAo5HGmvRMlF2eU/arcgis/rest/services/CorrectionalInstitutions/FeatureServer
- Layer: `CorrectionalInstitutions` (`esriGeometryPoint`)
- Owner: `OR_FRAMEWORK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
