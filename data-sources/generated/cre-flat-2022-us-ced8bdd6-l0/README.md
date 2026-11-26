# CRE Flat 2022: US

WorldWideView Rust data-source package for `arcgis.ced8bdd6d912.l0`.

ArcGIS FeatureServer layer 'US' from 'CRE Flat 2022'. The Community Resilience Estimates provides an easily understood metric for how at-risk every neighborhood in the United States is to the impacts of disasters. Contains estimates for the nation, states, counties, and tracts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ced8bdd6d9124263b4c9158232ee4201
- Service: https://services8.arcgis.com/DlJzJLOZpPXmMpWi/arcgis/rest/services/CRE_Flat_2022/FeatureServer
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
