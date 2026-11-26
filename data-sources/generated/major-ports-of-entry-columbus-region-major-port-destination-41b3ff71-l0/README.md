# Major Ports of Entry — Columbus Region Major Port Destination

WorldWideView Rust data-source package for `arcgis.41b3ff717b63.l0`.

ArcGIS FeatureServer layer 'Columbus_Region_Major_Port_Destination' from 'Major Ports of Entry'. Major port origin/destinations showing approximate transit times to the Columbus Region by truck, rail, and ocean. Includes major US coast ports as well as Mexico City.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41b3ff717b634cdabacacee2a3205dc8
- Service: https://services5.arcgis.com/5mGRyMY1aooqHJpu/arcgis/rest/services/Columbus_Region_Major_Port_Destination/FeatureServer
- Layer: `Columbus_Region_Major_Port_Destination` (`esriGeometryPoint`)
- Owner: `Columbus_Region`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
