# CRE Equity Flat 2021: US

WorldWideView Rust data-source package for `arcgis.5e762009ba54.l0`.

ArcGIS FeatureServer layer 'US' from 'CRE Equity Flat 2021'. The Community Resilience Estimates provides an easily understood metric for how at-risk every neighborhood in the United States is to the impacts of disasters. Contains estimates for the nation, states, counties, and tracts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5e762009ba5444068d11108f10b4a775
- Service: https://services8.arcgis.com/DlJzJLOZpPXmMpWi/arcgis/rest/services/CRE_Flat_2021/FeatureServer
- Layer: `US` (`esriGeometryPolygon`)
- Owner: `Census_OpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
