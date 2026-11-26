# Census 2020 SRR and Demographic Charcateristics — County Boundary

WorldWideView Rust data-source package for `arcgis.e137518f57cf.l0`.

ArcGIS FeatureServer layer 'County Boundary' from 'Census 2020 SRR and Demographic Charcateristics'. 2020 Census Self-Response Rate (ERR) with various demographic characteristics by 2020 census tract.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e137518f57cf4dbc96ac7139a224631e
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/Census_2020_SRR/FeatureServer
- Layer: `County Boundary` (`esriGeometryPolygon`)
- Owner: `DNiraula@isd.lacounty.gov_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
