# IDA Points Idalia Public View — IDA Points Idalia 2023

WorldWideView Rust data-source package for `arcgis.8db5d2b2ae28.l1`.

ArcGIS FeatureServer layer 'IDA_Points_Idalia_2023' from 'IDA_Points_Idalia_Public_View'. A publicly shared feature layer view of initial damage assessment points for Tropical Depression Ten (Idalia), August 2023. This view only displays features that have been designated as Affected, Minor, Major, or Destroyed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8db5d2b2ae28464e8c1f3664db2e5ed2
- Service: https://services.arcgis.com/ptvDyBs1KkcwzQNJ/arcgis/rest/services/IDA_Points_Idalia_Public_View/FeatureServer
- Layer: `IDA_Points_Idalia_2023` (`esriGeometryPoint`)
- Owner: `admin_emgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
