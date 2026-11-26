# TN Counties CART

WorldWideView Rust data-source package for `arcgis.cd862f7b5d81.l0`.

ArcGIS FeatureServer layer 'TN_Counties_CART' from 'TN 2024_2026 Drought Monitor Forage Loss_WFL1'. Web map showing the estimated percentage loss of forage due to drought conditions in 2024-2026.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd862f7b5d81499b97855be34b710f6f
- Service: https://services.arcgis.com/SXbDpmb7xQkk44JV/arcgis/rest/services/TN_2024_2026_Drought_Monitor_Forage_Loss_WFL1/FeatureServer
- Layer: `TN_Counties_CART` (`esriGeometryPolygon`)
- Owner: `daniel.jones4_nrcs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
