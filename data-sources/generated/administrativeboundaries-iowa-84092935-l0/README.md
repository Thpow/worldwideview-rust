# Administrative Boundaries — Iowa

WorldWideView Rust data-source package for `arcgis.840929358d8b.l0`.

ArcGIS FeatureServer layer 'Iowa' from 'AdministrativeBoundaries'. Backup DA service layers, primary offline feature access.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=840929358d8b42ec86eae7289946379d
- Service: https://services6.arcgis.com/NOS68nRymSXYpPkz/arcgis/rest/services/AdministrativeBoundaries/FeatureServer
- Layer: `Iowa` (`esriGeometryPolygon`)
- Owner: `IowaHSEMD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
