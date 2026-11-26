# Lot Building Areas — Town Addresses

WorldWideView Rust data-source package for `arcgis.a3988698afb7.l0`.

ArcGIS FeatureServer layer 'Town Addresses' from 'Lot _ Building Areas_WFL1'. This mapping application will allow you to look at the dimensions of parcels located within Town boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a3988698afb74967abd68b86ba594dfa
- Service: https://services2.arcgis.com/XdvFhNXsIDAT0k15/arcgis/rest/services/Lot___Building_Areas_WFL1/FeatureServer
- Layer: `Town Addresses` (`esriGeometryPoint`)
- Owner: `DraytonValleyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
