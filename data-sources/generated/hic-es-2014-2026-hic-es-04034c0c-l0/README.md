# HIC ES

WorldWideView Rust data-source package for `arcgis.04034c0cfeb6.l0`.

ArcGIS FeatureServer layer 'HIC_ES' from 'HIC_ES_2014_2026'. This dataset includes counts of emergency beds for people experiencing homelessness in San Diego County's 18 cities and unincorporated areas beginning in 2014 and updated annually (most current is 2026). Emergency bed counts include facility-based shelter beds, inclement weather beds, and hotel/motel vouchers. All shelter and bed information is pub

- ArcGIS item: https://www.arcgis.com/home/item.html?id=04034c0cfeb640be8c00724f784077b1
- Service: https://services1.arcgis.com/eGSDp8lpKe5izqVc/arcgis/rest/services/HIC_ES_2014_2024/FeatureServer
- Layer: `HIC_ES` (`esriGeometryPoint`)
- Owner: `HHub_SanDiego`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
