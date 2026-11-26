# Canada Floods

WorldWideView Rust data-source package for `arcgis.c36977cc7490.l0`.

ArcGIS FeatureServer layer 'Canada_Floods' from 'Canada_Floods'. Map of significant Canadian Floods extracted from the Canadian Disaster Database.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c36977cc74904c00aa17835e74cc863a
- Service: https://services.arcgis.com/QI0dObYawrKkuwDp/arcgis/rest/services/Canada_Floods/FeatureServer
- Layer: `Canada_Floods` (`esriGeometryPoint`)
- Owner: `DSSSGeography`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
