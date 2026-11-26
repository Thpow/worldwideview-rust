# Blue Light Special

WorldWideView Rust data-source package for `arcgis.698104451b62.l0`.

ArcGIS FeatureServer layer 'SDE.CallBoxes' from 'Blue Light Special'. Emergency call box layer with blue lighting

- ArcGIS item: https://www.arcgis.com/home/item.html?id=698104451b624c58a066ecd2396fdfb7
- Service: https://fis-gls.app.vanderbilt.edu/arcgis/rest/services/Data/EmergencyCallBoxes/FeatureServer
- Layer: `SDE.CallBoxes` (`esriGeometryPoint`)
- Owner: `herrij3_vanderbilt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
