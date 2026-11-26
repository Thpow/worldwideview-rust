# CRPHail

WorldWideView Rust data-source package for `arcgis.18e6f7e8ca28.l0`.

ArcGIS FeatureServer layer 'CRPHail' from 'CRPHail'. Large Hail Events in NWS Corpus Christi's county warning area from 1955 to 2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=18e6f7e8ca284d4f883e2479d575aa06
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/CRPHail/FeatureServer
- Layer: `CRPHail` (`esriGeometryPoint`)
- Owner: `NWS.CRP_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
