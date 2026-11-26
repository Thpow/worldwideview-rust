# Rain Gauges

WorldWideView Rust data-source package for `arcgis.8b1f7eb91f2e.l0`.

ArcGIS FeatureServer layer 'Rain Gauges' from 'Rain Gauges '. Locations of Rain gauges and weather stations throughout HWC catchment area 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b1f7eb91f2e42f69ce9cf6d20009bc1
- Service: https://services7.arcgis.com/9nlQUywsHzFwAwIM/arcgis/rest/services/Rain_Gauges_/FeatureServer
- Layer: `Rain Gauges` (`esriGeometryPoint`)
- Owner: `ELM_HWC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
