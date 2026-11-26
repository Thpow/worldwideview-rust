# Oregon USGSGages MaxCat December2025 Severe Weather

WorldWideView Rust data-source package for `arcgis.5073136b2ea3.l0`.

ArcGIS FeatureServer layer 'Oregon_USGSGages_MaxCat_December2025SevereWeather' from 'Oregon_USGSGages_MaxCat_December2025SevereWeather'. Stream gauge categories for the December 2025 severe weather event (dates of 12/16 through 12/20). This features the gauges that reached heights of action stage or higher.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5073136b2ea345059f612d87bc639939
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Oregon_USGSGages_MaxCat_December2025SevereWeather/FeatureServer
- Layer: `Oregon_USGSGages_MaxCat_December2025SevereWeather` (`esriGeometryPoint`)
- Owner: `Oregon_OEM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
