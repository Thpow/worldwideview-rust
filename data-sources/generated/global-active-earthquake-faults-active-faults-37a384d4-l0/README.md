# Global Active Earthquake Faults — Active Faults

WorldWideView Rust data-source package for `arcgis.37a384d4c1ef.l0`.

ArcGIS FeatureServer layer 'Active Faults' from 'Global Active Earthquake Faults'. This layer shows global active fault lines from information collected by the Global Earthquake Model Foundation. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=37a384d4c1ef4f56a33a40f291a634e9
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Active_Faults/FeatureServer
- Layer: `Active Faults` (`esriGeometryPolyline`)
- Owner: `dpisut_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
