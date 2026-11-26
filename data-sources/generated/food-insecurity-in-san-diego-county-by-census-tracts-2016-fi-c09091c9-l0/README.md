# Food Insecurity in San Diego County by Census Tracts 2016

WorldWideView Rust data-source package for `arcgis.c09091c9c3ba.l0`.

ArcGIS FeatureServer layer 'FI' from 'Food Insecurity in San Diego County by Census Tracts 2016'. Depicting the relative food insecurity by census tracts within San Diego County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c09091c9c3ba42b3b6af187281ea8f35
- Service: https://services1.arcgis.com/rvD4Y1nm1VbVDxJv/arcgis/rest/services/FI/FeatureServer
- Layer: `FI` (`esriGeometryPolygon`)
- Owner: `whcheung`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
