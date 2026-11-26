# LSR

WorldWideView Rust data-source package for `arcgis.b577447d05ad.l6`.

ArcGIS FeatureServer layer 'LSR' from 'Kentucky Flooding February 14-15, 2025'. The Kentucky flooding event on February 14, 2025, resulted in significant damage and loss of life. Approximately nine inches of rain fell, causing widespread flooding and at least 22 fatalities in Kentucky. The damage was extensive, with initial assessments indicating more than $50 million in damage to roads and infrastructure, including the destru

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b577447d05ad40f198c61ef63fcea0a5
- Service: https://services6.arcgis.com/LT1iWT50Endhh6TU/arcgis/rest/services/Kentucky_Flooding_February_14_15__2025/FeatureServer
- Layer: `LSR` (`esriGeometryPoint`)
- Owner: `jeffhuffman`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
