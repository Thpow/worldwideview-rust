# Non Forest Protection Area View — Non FPA Area

WorldWideView Rust data-source package for `arcgis.441044d52f7a.l0`.

ArcGIS FeatureServer layer 'Non FPA Area' from 'Non_Forest_Protection_Area_View'. Highlight areas inside the province of Alberta but outside the forest protection area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=441044d52f7a4fd1a17f2fab39a216dd
- Service: https://services.arcgis.com/Eb8P5h4CJk8utIBz/arcgis/rest/services/Non_Forest_Protection_Area_View/FeatureServer
- Layer: `Non FPA Area` (`esriGeometryPolygon`)
- Owner: `WMBappServices`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
