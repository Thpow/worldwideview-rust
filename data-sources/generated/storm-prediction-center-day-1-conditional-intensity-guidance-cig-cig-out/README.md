# Storm Prediction Center - Day 1 - Conditional Intensity Guidance (CIG) — CIG Outlook

WorldWideView Rust data-source package for `arcgis.d0d9f82fa325.l0`.

ArcGIS FeatureServer layer 'CIG_Outlook' from 'Storm Prediction Center - Day 1 -  Conditional Intensity Guidance (CIG)'. NWS Storm Prediction Center Conditional Intensity Guidance (CIG) — shows how intense severe weather could be if it occurs, covering tornado, wind, and hail hazards across the CONUS. Launched March 3, 2026. Synced hourly.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d0d9f82fa32541efb758952fa80fe435
- Service: https://services.arcgis.com/pGfbNJoYypmNq86F/arcgis/rest/services/NWS_SPC_CIG/FeatureServer
- Layer: `CIG_Outlook` (`esriGeometryPolygon`)
- Owner: `ARC_Jeff.Franzen_825009`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
