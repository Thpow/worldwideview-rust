# Canada Storms

WorldWideView Rust data-source package for `arcgis.4bec7cbc4dc9.l0`.

ArcGIS FeatureServer layer 'Canada_Storms' from 'Canada_Storms'. Map of significant Canadian Storms extracted from the Canadian Disaster Database.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4bec7cbc4dc9424ea78f3a772177f807
- Service: https://services.arcgis.com/QI0dObYawrKkuwDp/arcgis/rest/services/Canada_Storms/FeatureServer
- Layer: `Canada_Storms` (`esriGeometryPoint`)
- Owner: `DSSSGeography`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
