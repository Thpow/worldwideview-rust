# usgs hydrographs — hydro urls

WorldWideView Rust data-source package for `arcgis.b09f63c1669c.l0`.

ArcGIS FeatureServer layer 'hydro_urls' from 'usgs_hydrographs'. USGS stream gauges in VT with links to the hydrograph for 7/7/23-8/7/23

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b09f63c1669c47d9b9915278cb73a40a
- Service: https://services1.arcgis.com/jOKMO9vKmc98J4JC/arcgis/rest/services/hydro_urls/FeatureServer
- Layer: `hydro_urls` (`esriGeometryPoint`)
- Owner: `elisec@middlebury.edu_middlebury`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
