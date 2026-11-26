# Canada Wildfires

WorldWideView Rust data-source package for `arcgis.a86b8140196a.l0`.

ArcGIS FeatureServer layer 'Canada_Wildfires' from 'Canada_Wildfires'. Map of significant Canadian Wildfires extracted from the Canadian Disaster Database.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a86b8140196a45f9a6f01d4cf26a8610
- Service: https://services.arcgis.com/QI0dObYawrKkuwDp/arcgis/rest/services/Canada_Wildfires/FeatureServer
- Layer: `Canada_Wildfires` (`esriGeometryPoint`)
- Owner: `DSSSGeography`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
