# USA Coal Fields

WorldWideView Rust data-source package for `arcgis.5dffaad2b207.l0`.

ArcGIS FeatureServer layer 'Coal_Fields' from 'USA Coal Fields'. Coal Fields of the Conterminous United States from the 2013 U.S. Coal Resources and Reserves Assessment Project by the U.S. Geological Survey (USGS) Energy Resources Program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5dffaad2b2074d0dad20e9d5f52f6641
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Coal_Fields_view/FeatureServer
- Layer: `Coal_Fields` (`esriGeometryPolygon`)
- Owner: `esri_landscape2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
