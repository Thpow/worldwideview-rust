# State Senate District: StateSenateDistrict

WorldWideView Rust data-source package for `arcgis.6a20b5b42f32.l0`.

ArcGIS FeatureServer layer 'StateSenateDistrict' from 'State Senate District'. New York State Senate district boundaries for the City of New York. These district boundaries represent the redistricting as of the US Census 2000.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6a20b5b42f324854aefedbcb65960ef0
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/StateSenateDistrict_view/FeatureServer
- Layer: `StateSenateDistrict` (`esriGeometryPolygon`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
