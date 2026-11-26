# Bus Stops (Daniel.Dairo-Singerr Fredericton)

WorldWideView Rust data-source package for `arcgis.89a1f8bc2dc9.l1`.

ArcGIS FeatureServer layer 'Bus Stops' from 'Bus Stops'. City of Fredericton transit stop locations. Data provided and maintained by Fredericton Transit.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=89a1f8bc2dc94907ae3068491d2b6710
- Service: https://services2.arcgis.com/iLWAxhpxafhOza2U/arcgis/rest/services/BusStop_GTFS_August8/FeatureServer
- Layer: `Bus Stops` (`esriGeometryPoint`)
- Owner: `Daniel.Dairo-Singerr_Fredericton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
