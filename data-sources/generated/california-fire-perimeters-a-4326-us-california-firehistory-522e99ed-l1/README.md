# California Fire Perimeters — A 4326 US California FireHistory

WorldWideView Rust data-source package for `arcgis.522e99ed6753.l1`.

ArcGIS FeatureServer layer 'A__4326__US_California__FireHistory' from 'California Fire Perimeters'. Provides a reasonable view of the spatial distribution of past large fires. Due to missing perimeters (see Use Limitations) this layer should be used carefully...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=522e99ed67534692a6cc80e17a15ad2e
- Service: https://services2.arcgis.com/cFEFS0EWrhfDeVw9/arcgis/rest/services/California_Fire_Perimeters/FeatureServer
- Layer: `A__4326__US_California__FireHistory` (`esriGeometryPolygon`)
- Owner: `scene_viewer`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
