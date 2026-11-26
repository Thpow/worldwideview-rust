# Canada Avalanches — Canada Avalanche

WorldWideView Rust data-source package for `arcgis.c6122bc15346.l0`.

ArcGIS FeatureServer layer 'Canada_Avalanche' from 'Canada Avalanches'. Map of significant Canadian Avalanches extracted from the Canadian Disaster Database.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c6122bc153464a599cc21499b67fb635
- Service: https://services.arcgis.com/QI0dObYawrKkuwDp/arcgis/rest/services/Canada_Avalanche/FeatureServer
- Layer: `Canada_Avalanche` (`esriGeometryPoint`)
- Owner: `DSSSGeography`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
