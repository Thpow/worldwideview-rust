# England border

WorldWideView Rust data-source package for `arcgis.2f2fccb3590f.l0`.

ArcGIS FeatureServer layer 'England_border' from 'England border'. Represented as 2 lines. Border England/Wales. Border England/Scotland.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2f2fccb3590f4443912c7ac356463214
- Service: https://services1.arcgis.com/JZM7qJpmv7vJ0Hzx/arcgis/rest/services/England_border/FeatureServer
- Layer: `England_border` (`esriGeometryPolyline`)
- Owner: `grant.mcmellin_environment`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
