# Air Quality Health Index Observations in Canada — Air Quality Health Index Canada

WorldWideView Rust data-source package for `arcgis.468224c207c7.l0`.

ArcGIS FeatureServer layer 'AirQualityHealthIndexCanada' from 'Air Quality Health Index Observations in Canada'. This service displays the current air quality health index (AQHI) observations across 127 major locations in Canada, updated every hour sourced from Environment and Climate Change Canada (ECCC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=468224c207c74054a51e430f0c8b8d46
- Service: https://services.arcgis.com/wjcPoefzjpzCgffS/arcgis/rest/services/AirQualityHealthIndexCanada/FeatureServer
- Layer: `AirQualityHealthIndexCanada` (`esriGeometryPoint`)
- Owner: `EsriCanadaContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
