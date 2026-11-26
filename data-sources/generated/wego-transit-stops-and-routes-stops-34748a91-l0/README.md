# WeGo Transit Stops and Routes — Stops

WorldWideView Rust data-source package for `arcgis.34748a9173c8.l0`.

ArcGIS FeatureServer layer 'Stops' from 'WeGo Transit Stops and Routes'. This GIS dataset includes the stops and routes serviced by the Metropolitan Transit Authority of Nashville, Davidson County (MTA) and the Regional Transportation Authority of Middle Tennessee (RTA) operated by WeGo Public Transit, including the WeGo Star Commuter Rail.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=34748a9173c84e1cb3aaa8cfd88db49a
- Service: https://services7.arcgis.com/EGmB20G57rbr4fjI/arcgis/rest/services/WeGo_Transit_Stops_and_Routes/FeatureServer
- Layer: `Stops` (`esriGeometryPoint`)
- Owner: `hannah.schaefer`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
