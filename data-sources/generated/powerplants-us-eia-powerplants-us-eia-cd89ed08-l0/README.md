# PowerPlants US EIA

WorldWideView Rust data-source package for `arcgis.cd89ed08375e.l0`.

ArcGIS FeatureServer layer 'PowerPlants_US_EIA' from 'PowerPlants_US_EIA'. This data was created for the purpose of identifying and providing detailed information on operable electric generating plants in the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd89ed08375e42518ddc7477f2b5df03
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/PowerPlants_US_EIA/FeatureServer
- Layer: `PowerPlants_US_EIA` (`esriGeometryPoint`)
- Owner: `maps_ft`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
