# Major Watersheds in Los Angeles County — Watersheds

WorldWideView Rust data-source package for `arcgis.93bb7c1a5480.l0`.

ArcGIS FeatureServer layer 'Watersheds' from 'Major Watersheds in Los Angeles County'. This layer shows all major watersheds in LA County. Watershed include Los Angeles River, San Gabriel River, Ballona Creek, and Dominguez Channel and LA Harbor Watershed

- ArcGIS item: https://www.arcgis.com/home/item.html?id=93bb7c1a5480466499195c5bc7cd0b81
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/Watersheds/FeatureServer
- Layer: `Watersheds` (`esriGeometryPolygon`)
- Owner: `rpiamonte@dpw.lacounty.gov_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
