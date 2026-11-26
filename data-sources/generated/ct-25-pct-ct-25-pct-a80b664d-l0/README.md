# CT 25 PCT

WorldWideView Rust data-source package for `arcgis.a80b664d7731.l0`.

ArcGIS FeatureServer layer 'CT_25_PCT' from 'CT_25_PCT'. This layer shows only those census tracts that have a poverty rate of 25% or above

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a80b664d77314aada3fa7cf14ca108c7
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/CT_25_PCT/FeatureServer
- Layer: `CT_25_PCT` (`esriGeometryPolygon`)
- Owner: `FBernalJr@opportunity.lacounty.gov_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
