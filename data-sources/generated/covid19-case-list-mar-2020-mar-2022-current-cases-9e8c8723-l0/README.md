# COVID19 Case List (Mar 2020-Mar 2022): Current Cases

WorldWideView Rust data-source package for `arcgis.9e8c87232305.l0`.

ArcGIS FeatureServer layer 'Current Cases' from 'COVID19 Case List (Mar 2020-Mar 2022)'. A feature layer view used in the in the Coronavirus Case Dashboard and Community Impact Dashboard to view current case information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9e8c87232305436f977ae614c7278c0c
- Service: https://services1.arcgis.com/PRoAPGnMSUqvTrzq/arcgis/rest/services/CoronavirusCases_current/FeatureServer
- Layer: `Current Cases` (`esriGeometryPolygon`)
- Owner: `GIS.Data_MOCO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
