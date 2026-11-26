# GTD Dataset

WorldWideView Rust data-source package for `arcgis.7126a194f8c0.l0`.

ArcGIS FeatureServer layer 'pakistan_gtd_2016_2020_XYTableToPoint' from 'GTD_Dataset_WFL1'. The violence data comes from GTD(Global Terrorism Database) from 2016 to 2020. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7126a194f8c040689a100397d82cdf4a
- Service: https://services2.arcgis.com/I9cUOJUZvdGAJncI/arcgis/rest/services/GTD_Dataset_WFL1/FeatureServer
- Layer: `pakistan_gtd_2016_2020_XYTableToPoint` (`esriGeometryPoint`)
- Owner: `lyang371_gtmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
