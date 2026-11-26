# Critical Infrastructure — Bus Facilities

WorldWideView Rust data-source package for `arcgis.e243995d4468.l1`.

ArcGIS FeatureServer layer 'Bus_Facilities' from 'Critical Infrastructure'. Assets and Facilities for Texas from HazUS

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e243995d44684a6a982919a7e27d8c89
- Service: https://services9.arcgis.com/FF3qnCUixr5w9JQi/arcgis/rest/services/Assets_and_Facilities2_WFL1/FeatureServer
- Layer: `Bus_Facilities` (`esriGeometryPoint`)
- Owner: `esarow@esri.com_geoxc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
