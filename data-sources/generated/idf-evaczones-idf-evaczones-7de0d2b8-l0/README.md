# IDF_EvacZones: IDF_EvacZones

WorldWideView Rust data-source package for `arcgis.7de0d2b8589c.l0`.

ArcGIS FeatureServer layer 'IDF_EvacZones' from 'IDF_EvacZones'. A dataset containing evacuation zones as designated by the Israeli Defense Forces. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7de0d2b8589c4c5e908b29cf789c604a
- Service: https://services5.arcgis.com/SaBe5HMtmnbqSWlu/arcgis/rest/services/IDF_EvacZones/FeatureServer
- Layer: `IDF_EvacZones` (`esriGeometryPolygon`)
- Owner: `thestudyofwar`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
