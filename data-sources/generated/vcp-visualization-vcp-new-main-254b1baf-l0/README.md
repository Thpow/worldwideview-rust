# VCP Visualization — VCP New Main

WorldWideView Rust data-source package for `arcgis.254b1baf2517.l0`.

ArcGIS FeatureServer layer 'VCP_New_Main' from 'VCP Visualization'. This is the main table for visualizing the intersection between climate risk and social vulnerability in the Vulnerable Communities Platform (VCP). This is only for visualization. If you are looking for VCP data try VCP Tracts, VCP BlockGroups, VCP ZCTA or VCP CDP.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=254b1baf2517453692aea00ef73b54f8
- Service: https://services8.arcgis.com/Xr1lDrwMv89PhjD9/arcgis/rest/services/VCP_New_Main/FeatureServer
- Layer: `VCP_New_Main` (`esriGeometryPolygon`)
- Owner: `CB_5A_SPPD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
