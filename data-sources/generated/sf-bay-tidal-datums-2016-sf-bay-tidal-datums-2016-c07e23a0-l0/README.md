# SF Bay Tidal Datums (2016)

WorldWideView Rust data-source package for `arcgis.c07e23a0db56.l0`.

ArcGIS FeatureServer layer 'SF Bay Tidal Datums (2016)' from 'SF Bay Tidal Datums (2016)'. This study is the first comprehensive publication of tidal datums and extreme tides for San Francisco Bay. This modeling was conducted by AECOM as part of the FEMA SF Bay Coastal Study.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c07e23a0db5647bca2b02a87c5a0d65c
- Service: https://services2.arcgis.com/4Z9x989NrBVrvFwm/arcgis/rest/services/FEMA_AECOM_tidaldatums2016/FeatureServer
- Layer: `SF Bay Tidal Datums (2016)` (`esriGeometryPoint`)
- Owner: `bayrat_BCDC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
