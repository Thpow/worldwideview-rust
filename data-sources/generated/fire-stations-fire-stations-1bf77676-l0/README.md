# Fire Stations: Fire Stations

WorldWideView Rust data-source package for `arcgis.1bf776763a2d.l0`.

ArcGIS FeatureServer layer 'Fire Stations' from 'Fire Stations'. Metro Nashville Fire Department Stations, Station Numbers, and addresses.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1bf776763a2d405fb0ed5379018f0f2b
- Service: https://services2.arcgis.com/HdTo6HJqh92wn4D8/arcgis/rest/services/Fire_Station_Locations/FeatureServer
- Layer: `Fire Stations` (`esriGeometryPoint`)
- Owner: `NashvilleOpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
