# Districts and Boundaries — Town Boundaries

WorldWideView Rust data-source package for `arcgis.118c72682e98.l0`.

ArcGIS FeatureServer layer 'Town Boundaries' from 'Districts and Boundaries'. Group of boundary and district layers in San Miguel County Colorado. Includes town boundaries, school, fire, hospital, library, cemetery, transit, water conservancy, soil conservation, water commission, voting precincts, recreation and commissioner districts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=118c72682e984b24aaa4ecf121c3a42c
- Service: https://services.arcgis.com/aXqye4IXyXsdIpPb/arcgis/rest/services/Districts_and_Boundaries/FeatureServer
- Layer: `Town Boundaries` (`esriGeometryPolygon`)
- Owner: `HeatherW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
