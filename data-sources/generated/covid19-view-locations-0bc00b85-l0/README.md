# Covid19 View — Locations

WorldWideView Rust data-source package for `arcgis.0bc00b85ceea.l0`.

ArcGIS FeatureServer layer 'Locations' from 'Covid19_View'. Layer mapping the covid19 cases by location

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0bc00b85ceea451e9b13414433b9733c
- Service: https://services7.arcgis.com/mbEujVpJG0aE29fS/arcgis/rest/services/Covid19_View/FeatureServer
- Layer: `Locations` (`esriGeometryPoint`)
- Owner: `omolefhi_ubbw0`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
