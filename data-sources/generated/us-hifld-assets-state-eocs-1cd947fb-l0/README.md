# US HIFLD Assets — State EOCs

WorldWideView Rust data-source package for `arcgis.1cd947fb59b6.l0`.

ArcGIS FeatureServer layer 'State EOCs' from 'US HIFLD Assets'. Critical Assets from Homeland Infrastructure Foundation-Level Data (HIFLD) database for the United States. See https://hifld-geoplatform.opendata.arcgis.com/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1cd947fb59b64597aec7d5126d72b88c
- Service: https://services9.arcgis.com/FF3qnCUixr5w9JQi/arcgis/rest/services/US_HIFLD_Assets/FeatureServer
- Layer: `State EOCs` (`esriGeometryPoint`)
- Owner: `esarow@esri.com_geoxc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
