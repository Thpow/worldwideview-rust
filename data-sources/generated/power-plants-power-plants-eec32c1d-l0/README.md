# Power Plants (NWS.CYS noaa)

WorldWideView Rust data-source package for `arcgis.eec32c1d5b40.l0`.

ArcGIS FeatureServer layer 'Power_Plants' from 'Power_Plants'. Locations of Power Plants across the United States per HIFLD sources.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eec32c1d5b404fbfb261fea138232357
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Power_Plants/FeatureServer
- Layer: `Power_Plants` (`esriGeometryPoint`)
- Owner: `NWS.CYS_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
