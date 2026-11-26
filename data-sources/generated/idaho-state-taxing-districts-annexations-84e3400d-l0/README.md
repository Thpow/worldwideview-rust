# Idaho State Taxing Districts — Annexations

WorldWideView Rust data-source package for `arcgis.84e3400d0fc2.l0`.

ArcGIS FeatureServer layer 'Annexations' from 'Idaho State Taxing Districts'. 2025-2026 Taxing Districts in Idaho. This dataset is updated yearly, usually in early March. The Idaho State Tax Commission is not responsible for any errors or issues with this data. Do not use in 911 CAD system. V9

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84e3400d0fc248c8a1be649f368da958
- Service: https://services.arcgis.com/91hXl6NfvLGEi8x5/arcgis/rest/services/Idaho_City_Taxing_Districts/FeatureServer
- Layer: `Annexations` (`esriGeometryPolygon`)
- Owner: `Idaho_State_Tax_Comm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
