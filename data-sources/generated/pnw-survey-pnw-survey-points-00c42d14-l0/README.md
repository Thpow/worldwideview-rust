# PNW Survey — PNW survey points

WorldWideView Rust data-source package for `arcgis.00c42d14d3d0.l0`.

ArcGIS FeatureServer layer 'PNW_survey points' from 'PNW_Survey'. PNW Survey results starting on July 20th

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00c42d14d3d0490ba1bb0155b4e4617d
- Service: https://services5.arcgis.com/KXaIkxcKGQvBoaB1/arcgis/rest/services/PNW_Survey/FeatureServer
- Layer: `PNW_survey points` (`esriGeometryPoint`)
- Owner: `ksmith22`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
