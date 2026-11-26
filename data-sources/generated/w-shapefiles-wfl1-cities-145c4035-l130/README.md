# W shapefiles — Cities

WorldWideView Rust data-source package for `arcgis.145c40359822.l130`.

ArcGIS FeatureServer layer 'Cities' from 'W_shapefiles_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=145c403598224f1a9d7cc5fc53142291
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/W_shapefiles_WFL1/FeatureServer
- Layer: `Cities` (`esriGeometryPoint`)
- Owner: `verga060_UMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
