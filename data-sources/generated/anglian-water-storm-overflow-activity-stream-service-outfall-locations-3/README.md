# Anglian Water Storm Overflow Activity — stream service outfall locations

WorldWideView Rust data-source package for `arcgis.333c5c0600f9.l0`.

ArcGIS FeatureServer layer 'stream_service_outfall_locations' from 'Anglian Water Storm Overflow Activity'. Near real-time storm overflow event duration monitor (EDM) activity from Anglian Water Services. The purpose of this dataset is to contribute to Water UK’s National Storm Overflow Hub (NSOH)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=333c5c0600f94757b134b276ac4ad8b0
- Service: https://services3.arcgis.com/VCOY1atHWVcDlvlJ/arcgis/rest/services/stream_service_outfall_locations_view/FeatureServer
- Layer: `stream_service_outfall_locations` (`esriGeometryPoint`)
- Owner: `aParsons_ANG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
