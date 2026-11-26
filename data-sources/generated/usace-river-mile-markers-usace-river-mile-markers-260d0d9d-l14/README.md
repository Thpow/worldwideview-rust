# USACE River Mile Markers (Andy.Venuto Gohsep)

WorldWideView Rust data-source package for `arcgis.260d0d9d8777.l14`.

ArcGIS FeatureServer layer 'USACE River Mile Markers' from 'USACE River Mile Markers'. Sequential mile positions of navigable inland waterways and the Gulf Intracoastal Waterway. https://geospatial-usace.opendata.arcgis.com/datasets/604cdc08fe7d43cb90a0584a0b198875_0/about

- ArcGIS item: https://www.arcgis.com/home/item.html?id=260d0d9d87774a15962e05e59bd3426c
- Service: https://services5.arcgis.com/u5yHfzprqJwnv49V/arcgis/rest/services/USACE_River_Mile_Markers/FeatureServer
- Layer: `USACE River Mile Markers` (`esriGeometryPoint`)
- Owner: `Andy.Venuto_GOHSEP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
