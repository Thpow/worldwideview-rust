# Utah Hazard Mitigation Mapping Database — survey

WorldWideView Rust data-source package for `arcgis.85856291d140.l0`.

ArcGIS FeatureServer layer 'survey' from 'Utah Hazard Mitigation Mapping Database'. Statewide Utah hazard mitigation project records collected through a collaborative survey and used to track project status, funding, costs, and hazard reduction efforts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85856291d1404a958f330709cbb30d10
- Service: https://services6.arcgis.com/KaHXE9OkiB9e63uE/arcgis/rest/services/service_0e6f1c935f32413eb5231c135be892cf/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `Utah_EmergencyMgmt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
