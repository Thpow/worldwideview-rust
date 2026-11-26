# Aquaculture — Native Oyster Cultivation

WorldWideView Rust data-source package for `arcgis.23017db80d53.l8`.

ArcGIS FeatureServer layer 'Native Oyster Cultivation' from 'Aquaculture'. This service 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=23017db80d5344c2bc6f6909df0b4d10
- Service: https://services.arcgis.com/JJzESW51TqeY9uat/arcgis/rest/services/Aquaculture/FeatureServer
- Layer: `Native Oyster Cultivation` (`esriGeometryPoint`)
- Owner: `geography.mmo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
