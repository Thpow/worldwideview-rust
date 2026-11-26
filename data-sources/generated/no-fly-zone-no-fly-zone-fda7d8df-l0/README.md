# No Fly Zone

WorldWideView Rust data-source package for `arcgis.fda7d8dff5c4.l0`.

ArcGIS FeatureServer layer 'No_Fly_Zone' from 'No Fly Zone'. Layer displaying a 3000 foot buffer around Kings Bay Submarine Base. This is intended to display the "No Fly Zone" for drone and other small aircraft.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fda7d8dff5c4486baad8c894f68aac25
- Service: https://services1.arcgis.com/AECh5O9fewZ8QE4X/arcgis/rest/services/No_Fly_Zone/FeatureServer
- Layer: `No_Fly_Zone` (`esriGeometryPolygon`)
- Owner: `CityofStMarysGA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
