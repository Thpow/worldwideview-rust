# Solar Survey Site — Top Solar Farm Sites

WorldWideView Rust data-source package for `arcgis.44d95060aafe.l0`.

ArcGIS FeatureServer layer 'Top Solar Farm Sites' from 'Solar Survey Site'. This map shows three potential solar farm sites in Warren County, NJ based on slope, aspect, elevation, and location.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44d95060aafe4a14813f9bc6b3140b5e
- Service: https://services8.arcgis.com/CBiB2HwHGXUi8D4Y/arcgis/rest/services/Solar_Survey_Site/FeatureServer
- Layer: `Top Solar Farm Sites` (`esriGeometryPolygon`)
- Owner: `sharpj37_rowanuniversity`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
