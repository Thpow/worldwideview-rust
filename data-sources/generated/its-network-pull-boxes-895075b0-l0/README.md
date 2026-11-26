# ITS Network — Pull Boxes

WorldWideView Rust data-source package for `arcgis.895075b086c6.l0`.

ArcGIS FeatureServer layer 'Pull Boxes' from 'ITS Network'. This layer contains locations of the City-owned ITS system including fiber optic cable "pull boxes," approximate locations of conduit, and "Call Before you Dig" areas in the City of Johns Creek, GA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=895075b086c64ba2886027800ab719de
- Service: https://services1.arcgis.com/bqfNVPUK3HOnCFmA/arcgis/rest/services/ITS_Network/FeatureServer
- Layer: `Pull Boxes` (`esriGeometryPoint`)
- Owner: `JohnsCreekGA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
