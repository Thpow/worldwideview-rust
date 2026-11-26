# School District (maps.nyc.data)

WorldWideView Rust data-source package for `arcgis.5058720ff5cb.l0`.

ArcGIS FeatureServer layer 'SchoolDistrict' from 'School District'. The current NYC School District boundaries. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5058720ff5cb4fda8782400e1098cc40
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/SchoolDistrict_view/FeatureServer
- Layer: `SchoolDistrict` (`esriGeometryPolygon`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
