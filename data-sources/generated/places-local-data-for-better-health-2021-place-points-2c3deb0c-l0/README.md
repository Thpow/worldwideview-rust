# Places — Place Points (data cdc places)

WorldWideView Rust data-source package for `arcgis.2c3deb0c05a7.l0`.

ArcGIS FeatureServer layer 'Place Points' from 'PLACES: Local Data for Better Health 2021'. PLACES: Local data for better health---This service provides Centers for Disease Control and Prevention (CDC) model-based estimates for 36 chronic disease related measures at county, place, census tract and ZCTA levels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c3deb0c05a748b391ea8c9cf9903588
- Service: https://services3.arcgis.com/ZvidGQkLaDJxRSJ2/arcgis/rest/services/CDC_PLACES_2021/FeatureServer
- Layer: `Place Points` (`esriGeometryPoint`)
- Owner: `data_cdc_places`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
