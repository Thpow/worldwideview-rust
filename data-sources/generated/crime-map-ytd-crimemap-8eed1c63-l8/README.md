# Crime Map YTD — CrimeMap

WorldWideView Rust data-source package for `arcgis.8eed1c635efb.l8`.

ArcGIS FeatureServer layer 'CrimeMap' from 'Crime Map YTD'. Crime Map dataset highlighting a list of offence categories reported by Ottawa Police Service.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8eed1c635efb4b699d6cc43680d7f670
- Service: https://services7.arcgis.com/2vhcNzw0NfUwAD3d/arcgis/rest/services/CrimeMap_YTD/FeatureServer
- Layer: `CrimeMap` (`esriGeometryPoint`)
- Owner: `OttawaPoliceService`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
