# water Taxi Network — water Taxi Stops

WorldWideView Rust data-source package for `arcgis.522294c698ad.l0`.

ArcGIS FeatureServer layer 'waterTaxiStops' from 'waterTaxiNetwork'. Feature layer set for the water taxi network in the Baltimore Harbor.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=522294c698ad403f8963144d56ee2292
- Service: https://services3.arcgis.com/ZTvQ9NuONePFYofE/arcgis/rest/services/waterTaxiNetwork/FeatureServer
- Layer: `waterTaxiStops` (`esriGeometryPoint`)
- Owner: `baltimoreDOT_plan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
