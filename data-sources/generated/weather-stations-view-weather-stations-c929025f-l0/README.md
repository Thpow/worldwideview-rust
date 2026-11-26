# Weather Stations view — Weather Stations

WorldWideView Rust data-source package for `arcgis.c929025ffa6b.l0`.

ArcGIS FeatureServer layer 'Weather Stations' from 'Weather Stations view'. Location of all SCE Weather stations shown as points on map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c929025ffa6b4801b6b53fe3fa8d220a
- Service: https://services6.arcgis.com/7ldwmV3MFwjrElY8/arcgis/rest/services/Weather_Stations_view/FeatureServer
- Layer: `Weather Stations` (`esriGeometryPoint`)
- Owner: `APPID_WISDM_TEST`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
