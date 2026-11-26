# Global Wind Power Tracker

WorldWideView Rust data-source package for `arcgis.58b9ec71728c.l0`.

ArcGIS FeatureServer layer 'WindPowerTracker' from 'Global Wind Power Tracker'. The Global Wind Power Tracker shows the locations of wind farms around the world based on the June 2024 update by the Global Energy Monitor. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=58b9ec71728c40f3b8a6f37bacf0124e
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Wind_Power_Tracker_view/FeatureServer
- Layer: `WindPowerTracker` (`esriGeometryPoint`)
- Owner: `dpisut_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
