# Winter Data Viewer — Snow Clubs

WorldWideView Rust data-source package for `arcgis.372fa2509997.l1`.

ArcGIS FeatureServer layer 'Snow_Clubs' from 'Winter_Data_Viewer'. All data for snowmobile map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=372fa250999742f3bbe0c5b9f2ab58a7
- Service: https://services7.arcgis.com/LGPuarWzV666N2Mz/arcgis/rest/services/Winter_Data_Viewer/FeatureServer
- Layer: `Snow_Clubs` (`esriGeometryPoint`)
- Owner: `mtrecmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
