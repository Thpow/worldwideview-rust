# CVA Drought Risk

WorldWideView Rust data-source package for `arcgis.0d369e45d639.l0`.

ArcGIS FeatureServer layer 'Drought Risk' from 'CVA Drought Risk'. Latest Data from the Drinking Water Needs Assessment conducted by the CA State Water Resources Control Board

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0d369e45d6394f7b8d1e79a85654e0d0
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/CVA_Drought_Risk/FeatureServer
- Layer: `Drought Risk` (`esriGeometryPolygon`)
- Owner: `RGraham@isd.lacounty.gov_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
