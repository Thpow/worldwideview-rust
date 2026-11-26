# July 26th FFWs

WorldWideView Rust data-source package for `arcgis.7f21e8f08092.l0`.

ArcGIS FeatureServer layer 'July_26th_FFWs' from 'July 26th FFWs'. Flash Flood Warnings issued for the July 26th, 2022 heavy rainfall event in St. Louis, MO.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f21e8f080924665bd058b0382e18fdd
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/July_26th_FFWs/FeatureServer
- Layer: `July_26th_FFWs` (`esriGeometryPolygon`)
- Owner: `NWS.LSX_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
