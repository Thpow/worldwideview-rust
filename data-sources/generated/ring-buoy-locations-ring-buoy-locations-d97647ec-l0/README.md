# Ring Buoy Locations

WorldWideView Rust data-source package for `arcgis.d97647ecf00b.l0`.

ArcGIS FeatureServer layer 'Ring_Buoy_Locations' from 'Ring Buoy Locations'. This data and mapping shows the Ring Buoy Locations within Co. Monaghan. Currently there are 67 Ring Buoy locations in Co. Monaghan along rivers and lakes. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d97647ecf00b4beda7952e8f64398060
- Service: https://services-eu1.arcgis.com/YDJmfAKmZVpOnK2Q/arcgis/rest/services/Ring_Buoy_Locations/FeatureServer
- Layer: `Ring_Buoy_Locations` (`esriGeometryPoint`)
- Owner: `monaghancoco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
