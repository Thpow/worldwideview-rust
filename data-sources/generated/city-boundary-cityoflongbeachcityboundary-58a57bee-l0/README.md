# City Boundary: CityOfLongBeachCityBoundary

WorldWideView Rust data-source package for `arcgis.58a57bee6bf9.l0`.

ArcGIS FeatureServer layer 'CityOfLongBeachCityBoundary' from 'City Boundary'. City of Long Beach Unofficial City Limit Boundary layer. The City Boundary is commonly used to support map cartography that highlights the Port of Long Beach and shore line. This is not the official City Limits.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=58a57bee6bf94db9b059a95e141db7a5
- Service: https://services6.arcgis.com/yCArG7wGXGyWLqav/arcgis/rest/services/City_Of_Long_Beach_City_Boundary/FeatureServer
- Layer: `CityOfLongBeachCityBoundary` (`esriGeometryPolygon`)
- Owner: `arcgis_clb`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
