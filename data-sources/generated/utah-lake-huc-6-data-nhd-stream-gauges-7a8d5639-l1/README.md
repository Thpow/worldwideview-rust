# Utah Lake HUC 6 Data — NHD Stream Gauges

WorldWideView Rust data-source package for `arcgis.7a8d5639f8ef.l1`.

ArcGIS FeatureServer layer 'NHD Stream Gauges' from 'Utah Lake HUC 6 Data'. Data layers clipped to the HUC 6 boundary surrounding Utah Lake.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7a8d5639f8ef411391a75bed182903f7
- Service: https://services9.arcgis.com/eNX73FDxjlKFtCtH/arcgis/rest/services/Utah_Lake_HUC6_Data/FeatureServer
- Layer: `NHD Stream Gauges` (`esriGeometryPoint`)
- Owner: `Deanna.Semenyuk@jacobs.com_Jacobs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
