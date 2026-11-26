# OurAirports

WorldWideView Rust data-source package for `arcgis.30fa4d60af92.l0`.

ArcGIS FeatureServer layer 'OurAirports' from 'OurAirports'. OurAirports covered for Arctic nations was harvested and processed by country on October 5, 2023 from https://ourairports.com/ 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=30fa4d60af9241fd86e7f25254e039cb
- Service: https://services7.arcgis.com/ajJK0gHOQuH68xkx/arcgis/rest/services/OurAirports/FeatureServer
- Layer: `OurAirports` (`esriGeometryPoint`)
- Owner: `arcticAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
