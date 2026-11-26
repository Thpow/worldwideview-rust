# Stream Gages — NWS Gage Stations

WorldWideView Rust data-source package for `arcgis.f6dbeb900f61.l1`.

ArcGIS FeatureServer layer 'NWS Gage Stations' from 'Stream_Gages'. NWS Forecast Points, USGS Active Gages, LCRA and COA gages from Kisters

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f6dbeb900f61491aaa493c7a4f42e612
- Service: https://services1.arcgis.com/7DRakJXKPEhwv0fM/arcgis/rest/services/Stream_Gages/FeatureServer
- Layer: `NWS Gage Stations` (`esriGeometryPoint`)
- Owner: `dkarctur`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
