# US Power Plants — PowerPlants US 201511

WorldWideView Rust data-source package for `arcgis.4960d9ee7425.l0`.

ArcGIS FeatureServer layer 'PowerPlants_US_201511' from 'US Power Plants'. Operable electric generating plants in the United States by energy source. This includes all plants that are operating, on standby, or short- or long-term out of service with a combined nameplate capacity of 1 MW or more.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4960d9ee742540c595e625daf86950cd
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/US_PowerPlants/FeatureServer
- Layer: `PowerPlants_US_201511` (`esriGeometryPoint`)
- Owner: `Esri_GeoInquiry_Grade4`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
