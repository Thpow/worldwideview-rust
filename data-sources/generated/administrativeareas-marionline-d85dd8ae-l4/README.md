# Administrative Areas — MarionLine

WorldWideView Rust data-source package for `arcgis.d85dd8ae169f.l4`.

ArcGIS FeatureServer layer 'MarionLine' from 'AdministrativeAreas'. Layer showing the extent of cities, counties, school district and UGBs for the Marion County region.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d85dd8ae169f495081558bc0f7d49796
- Service: https://services1.arcgis.com/sYGZnQPdJ0azuLyn/arcgis/rest/services/AdministrativeAreaService/FeatureServer
- Layer: `MarionLine` (`esriGeometryPolyline`)
- Owner: `Marion_County`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
