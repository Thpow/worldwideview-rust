# Historic Communities

WorldWideView Rust data-source package for `arcgis.85f2d0974538.l0`.

ArcGIS FeatureServer layer 'Historic Communities' from 'LangleysHistoricPlaces_HFL_11_02_2018'. Heritage Locations (Point) and Areas (Polygons)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85f2d097453845c6b3f4c740863bdcd7
- Service: https://services5.arcgis.com/frpHL0Fv8koQRVWY/arcgis/rest/services/LangleysHistoricPlaces_HFL_11_02_2018/FeatureServer
- Layer: `Historic Communities` (`esriGeometryPoint`)
- Owner: `tmagnusson_TOL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
