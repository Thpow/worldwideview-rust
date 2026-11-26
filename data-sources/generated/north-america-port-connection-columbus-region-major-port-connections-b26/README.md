# North America Port Connection — Columbus Region Major Port Connections

WorldWideView Rust data-source package for `arcgis.b266aa5da79b.l0`.

ArcGIS FeatureServer layer 'Columbus_Region_Major_Port_Connections' from 'North America Port Connection'. Major port origin/destinations connection lines showing approximate transit times to the Columbus Region by truck, rail, and ocean. Includes major US coast ports as well as Mexico City.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b266aa5da79b4ad6b487b77440cc4af8
- Service: https://services5.arcgis.com/5mGRyMY1aooqHJpu/arcgis/rest/services/Columbus_Region_Major_Port_Connections/FeatureServer
- Layer: `Columbus_Region_Major_Port_Connections` (`esriGeometryPolyline`)
- Owner: `Columbus_Region`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
