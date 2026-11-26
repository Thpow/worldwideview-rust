# ACLED Africa 2017

WorldWideView Rust data-source package for `arcgis.7f97e0e727d7.l0`.

ArcGIS FeatureServer layer 'ACLED_Africa_2017' from 'ACLED Africa armed conflict events, Jan 2017 – June 2017'. Armed conflict events in Africa, Jan 1, 2017 – June 17, 2017. Extracted from the ACLED database.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f97e0e727d74caa915dfc64f804fba6
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/ACLED_Africa_2017/FeatureServer
- Layer: `ACLED_Africa_2017` (`esriGeometryPoint`)
- Owner: `StoryMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
