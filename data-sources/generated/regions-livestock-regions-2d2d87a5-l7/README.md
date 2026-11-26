# livestock regions

WorldWideView Rust data-source package for `arcgis.2d2d87a5dc86.l7`.

ArcGIS FeatureServer layer 'livestock_regions' from 'Regions'. Regions of the Russian Empire, mid-19th century

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d2d87a5dc86498abd29f1d0a5534dcf
- Service: https://services1.arcgis.com/qN3V93cYGMKQCOxL/arcgis/rest/services/Regions/FeatureServer
- Layer: `livestock_regions` (`esriGeometryPolygon`)
- Owner: `kao982_Harvard_CGA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
