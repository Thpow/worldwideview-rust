# USA Water Bodies: USA Water Bodies

WorldWideView Rust data-source package for `arcgis.9dff3cf64670.l0`.

ArcGIS FeatureServer layer 'USA Water Bodies' from 'USA Water Bodies'. This layer presents the water feature areas of the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9dff3cf646704abd9e74265f02abeb09
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Water_Bodies/FeatureServer
- Layer: `USA Water Bodies` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
