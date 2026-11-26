# Virginia HIFLD Assets — State Emergency Operations Centers

WorldWideView Rust data-source package for `arcgis.b3da507011f4.l0`.

ArcGIS FeatureServer layer 'State Emergency Operations Centers' from 'Virginia HIFLD Assets'. Critical Assets from Homeland Infrastructure Foundation-Level Data (HIFLD) database for state of Virginia. See https://hifld-geoplatform.opendata.arcgis.com/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b3da507011f44eb09991a0ab572d8752
- Service: https://services9.arcgis.com/FF3qnCUixr5w9JQi/arcgis/rest/services/Virginia_HIFLD_Assets/FeatureServer
- Layer: `State Emergency Operations Centers` (`esriGeometryPoint`)
- Owner: `esarow@esri.com_geoxc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
