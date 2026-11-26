# Road Construction

WorldWideView Rust data-source package for `arcgis.e2a21896b7a4.l0`.

ArcGIS FeatureServer layer 'RoadConstruction' from 'Construction'. Developed to geocode specific address locations, build upon road classification, link to external databases within Transportation and Works Department and provide fire and safety address matching for emergency calls.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e2a21896b7a4431ca8387d2567018f2b
- Service: https://services1.arcgis.com/yIQ9Pn6suWK4pNeH/arcgis/rest/services/Construction/FeatureServer
- Layer: `RoadConstruction` (`esriGeometryPolyline`)
- Owner: `kingarcgisonline`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
