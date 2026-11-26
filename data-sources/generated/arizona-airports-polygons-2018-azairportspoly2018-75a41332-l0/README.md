# Arizona Airports Polygons 2018 — AZ Airports Poly2018

WorldWideView Rust data-source package for `arcgis.75a41332e891.l0`.

ArcGIS FeatureServer layer 'AZAirportsPoly2018' from 'Arizona Airports Polygons 2018'. U.S. and Canada Airports provides the boundaries for thousands of airports and runways.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=75a41332e891439daa79440ba05213e6
- Service: https://services1.arcgis.com/XAiBIVuto7zeZj1B/arcgis/rest/services/AZAirportsPoly2018/FeatureServer
- Layer: `AZAirportsPoly2018` (`esriGeometryPolygon`)
- Owner: `SThompson@azdot.gov_adot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
