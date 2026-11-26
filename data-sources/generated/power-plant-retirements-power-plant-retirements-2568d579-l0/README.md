# Power Plant Retirements

WorldWideView Rust data-source package for `arcgis.2568d5793e84.l0`.

ArcGIS FeatureServer layer 'Power_Plant_Retirements' from 'Power Plant Retirements'. A file that compiles US Energy Information Administration (EIA) power plant data and displays recent and expected power plant retirements.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2568d5793e84438bb7c37ad6abe2c130
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Power_Plant_Retirements/FeatureServer
- Layer: `Power_Plant_Retirements` (`esriGeometryPoint`)
- Owner: `aseifert_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
