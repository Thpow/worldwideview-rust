# IsraeliEvacuationZone: Israeli Evacuation Zone

WorldWideView Rust data-source package for `arcgis.c09a66e79a9e.l0`.

ArcGIS FeatureServer layer 'Israeli Evacuation Zone' from 'IsraeliEvacuationZone'. Israeli evacuation zone announced on October 16, 2023, for 28 communities. Updated on February 17, 2025 to conform to Living Atlas borders

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c09a66e79a9e43ff848c7dd481cbfb40
- Service: https://services5.arcgis.com/SaBe5HMtmnbqSWlu/arcgis/rest/services/IsraeliEvacuationZone/FeatureServer
- Layer: `Israeli Evacuation Zone` (`esriGeometryPolygon`)
- Owner: `gbarros_understandingwar`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
