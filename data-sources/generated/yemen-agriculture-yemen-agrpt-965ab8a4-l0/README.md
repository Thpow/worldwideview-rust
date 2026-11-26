# Yemen Agriculture — Yemen AgrPT

WorldWideView Rust data-source package for `arcgis.965ab8a4a430.l0`.

ArcGIS FeatureServer layer 'Yemen_AgrPT' from 'Yemen Agriculture'. These feature classes provide information about the regions of the country of Yemen. The point features display the locations of food shortages within the country of Yemen and the shape features provide information about the effects to crop and livestock in the region.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=965ab8a4a430484dab4e2a79187a04a7
- Service: https://services3.arcgis.com/ucZrfBbFZZHIzPBO/arcgis/rest/services/Yemen_Agriculture/FeatureServer
- Layer: `Yemen_AgrPT` (`esriGeometryPoint`)
- Owner: `vmonk1V`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
