# buoy 2011

WorldWideView Rust data-source package for `arcgis.51fbda656ea1.l46`.

ArcGIS FeatureServer layer 'buoy_2011' from 'buoy_2011'. Some buoys involved in Robin Owings' buoy survey project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=51fbda656ea1490da1d737326bdd7d84
- Service: https://services1.arcgis.com/0EOqWPtpCmgQr2ay/arcgis/rest/services/buoy_2011/FeatureServer
- Layer: `buoy_2011` (`esriGeometryPoint`)
- Owner: `agruber22@COAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
