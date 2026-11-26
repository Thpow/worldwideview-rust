# Boston Jobs within 30 Min of Transit

WorldWideView Rust data-source package for `arcgis.000aa35dd25c.l0`.

ArcGIS FeatureServer layer 'Boston_Jobs_within_30_Min_of_Transit' from 'Boston Jobs within 30 Min of Transit'. This 2017 dataset comes from the University of Minnesota Center for Transportation Studies, Accessibility Observatory. It was created using GTFS (General Transit Feed Specification) data for all public transit options, Employment Census Data, OpenStreets Maps, and pedestrian and road networks to calculate the number of jobs accessible within 30 min

- ArcGIS item: https://www.arcgis.com/home/item.html?id=000aa35dd25c4ae5a46599f2c0628191
- Service: https://services.arcgis.com/sFnw0xNflSi8J0uh/arcgis/rest/services/Boston_Jobs_within_30_Min_of_Transit/FeatureServer
- Layer: `Boston_Jobs_within_30_Min_of_Transit` (`esriGeometryPolygon`)
- Owner: `BostonGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
