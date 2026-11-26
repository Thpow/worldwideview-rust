# Points of Interest

WorldWideView Rust data-source package for `arcgis.75e2705d3308.l0`.

ArcGIS FeatureServer layer 'Points of Interest' from 'Points of Interest'. This dataset was developed to support the general public in locating points of interest in Jacksonville, NC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=75e2705d330842f280c5d37c4eeafe82
- Service: https://cjaxgisweb.jacksonvillenc.gov/arcgis/rest/services/CityPublicData/Points_of_Interest/FeatureServer
- Layer: `Points of Interest` (`esriGeometryPoint`)
- Owner: `gisadmin_coj`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
