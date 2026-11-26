# Community Resilience Estimates 2022 — Tract

WorldWideView Rust data-source package for `arcgis.e8f5ff5ac7a3.l3`.

ArcGIS FeatureServer layer 'Tract' from 'Community Resilience Estimates 2022: Census Tracts'. The Community Resilience Estimates (CRE) provides an easily understood metric for how socially vulnerable every neighborhood in the United States is to the impacts of disasters. Contains estimates for the nation, states, counties, and tracts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e8f5ff5ac7a347b3a95076ed41749583
- Service: https://services8.arcgis.com/DlJzJLOZpPXmMpWi/arcgis/rest/services/CRE_2022_Tracts_view/FeatureServer
- Layer: `Tract` (`esriGeometryPolygon`)
- Owner: `Census_OpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
