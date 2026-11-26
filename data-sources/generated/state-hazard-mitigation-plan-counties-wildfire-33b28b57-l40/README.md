# State Hazard Mitigation Plan Counties — wildfire

WorldWideView Rust data-source package for `arcgis.33b28b57b2ba.l40`.

ArcGIS FeatureServer layer 'wildfire' from 'State Hazard Mitigation Plan Counties'. This layer represents the 58 Counties throughout California, and has related data to all of the hazard risk assessment results conducted as part of the 2023 State Hazard Mitigation Plan Updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=33b28b57b2ba47989653aaf89a9b1d59
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/State_Hazard_Mitigation_Plan_Counties/FeatureServer
- Layer: `wildfire` (`esriGeometryPolygon`)
- Owner: `SHMP_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
