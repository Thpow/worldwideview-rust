# U.S. Wind Turbines

WorldWideView Rust data-source package for `arcgis.009a37dd62b2.l0`.

ArcGIS FeatureServer layer 'uswtdb_v2_20200109' from 'U.S. Wind Turbines'. The purpose of this information is to provide a regularly updated, publicly available, spatially referenced, national dataset made up almost entirely of...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=009a37dd62b2491287d7da02ec697cf1
- Service: https://services1.arcgis.com/CD5mKowwN6nIaqd8/arcgis/rest/services/Infrastructure_HVRA_Source_Data_uswtdb_v2_20200109/FeatureServer
- Layer: `uswtdb_v2_20200109` (`esriGeometryPoint`)
- Owner: `lindsjor@oregonstate.edu_OSUGISci`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
