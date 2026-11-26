# Thermal Springs in the U.S. (feature layer): hot_springs

WorldWideView Rust data-source package for `arcgis.365b672c6afe.l0`.

ArcGIS FeatureServer layer 'hot_springs' from 'Thermal Springs in the U.S. (feature layer)'. A feature layer showing the locations and temperatures of thermal springs in the U.S. as published in 1980 by NOAA's National Centers for Environmental Information (NCEI).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=365b672c6afe4d76a930d727b6e58d82
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/hot_springs/FeatureServer
- Layer: `hot_springs` (`esriGeometryPoint`)
- Owner: `ncei_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
