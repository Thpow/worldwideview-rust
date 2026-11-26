# Community Equity Index (CEI) — CEI Scores

WorldWideView Rust data-source package for `arcgis.c985a927a476.l0`.

ArcGIS FeatureServer layer 'CEI Scores' from 'Community Equity Index (CEI)'. Promoting a general understanding of geographic disparities in Montgomery County to inform planning and other public policy decisions.The Community Equity Index (CEI) scores each tract’s level of advantage or disadvantage based on the proportion of residents with various socio-economic characteristics relative to county averages. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c985a927a47648bdb588456dac4c639e
- Service: https://services1.arcgis.com/HbzrdBZjOwNHp70P/arcgis/rest/services/CEI_Scores/FeatureServer
- Layer: `CEI Scores` (`esriGeometryPolygon`)
- Owner: `jay.mukherjee`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
