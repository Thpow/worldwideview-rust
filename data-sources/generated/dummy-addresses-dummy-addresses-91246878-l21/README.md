# Dummy Addresses

WorldWideView Rust data-source package for `arcgis.912468786044.l21`.

ArcGIS FeatureServer layer 'Dummy Addresses' from 'Dummy Addresses'. A point feature layer depicting the spatial location of dummy addresses in and around the City of Oxford, Ohio, USA. Dummy addresses can include those assigned for cell poles, utility poles, traffic signals, EV charging stations, general site locations, or other features not related to a specific building, unit, or property.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9124687860444d018d6d0b0559c18a7a
- Service: https://services2.arcgis.com/FS7YxIXpWoaR2sAe/arcgis/rest/services/Dummy_Addresses/FeatureServer
- Layer: `Dummy Addresses` (`esriGeometryPoint`)
- Owner: `zmoore@cityofoxford.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
