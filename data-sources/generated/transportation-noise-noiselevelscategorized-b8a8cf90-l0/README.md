# Transportation Noise — Noise Levels Categorized

WorldWideView Rust data-source package for `arcgis.b8a8cf90bb67.l0`.

ArcGIS FeatureServer layer 'NoiseLevelsCategorized' from 'Transportation Noise'. This feature layer, also referred to as an overlay on the Environmental Health Disparities (EHD) Map, shows the average transportation noise over a 24-hour period, measured in Decibels, A-weighted — Equivalent Continuous Sound Level (dBA LAeq), a unit that reflects how people hear sound. It combines noise from roads, rail, and aircraft into a singl

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8a8cf90bb6745dd890682540cc2ddd2
- Service: https://services8.arcgis.com/rGGrs6HCnw87OFOT/arcgis/rest/services/NoiseLevelsCategorized/FeatureServer
- Layer: `NoiseLevelsCategorized` (`esriGeometryPoint`)
- Owner: `Shelby.Bradford@doh.wa.gov_WADOH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
