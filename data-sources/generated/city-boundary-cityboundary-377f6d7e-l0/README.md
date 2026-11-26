# City boundary (Tooele City)

WorldWideView Rust data-source package for `arcgis.377f6d7ed5d7.l0`.

ArcGIS FeatureServer layer 'CityBoundary' from 'City boundary'. These data were first created through a cooperative effort of the Governor's Office of Planning and Budget, the Utah Department of Transportation, the Utah State Tax Commission, and AGRC. All incorporated municipalities in the state through dates varying from 1984 to 1992 were initially represented. Updates for further annexations and disconnection

- ArcGIS item: https://www.arcgis.com/home/item.html?id=377f6d7ed5d74441b79bb50b80595e19
- Service: https://services3.arcgis.com/3PP5uLqByhZNekjG/arcgis/rest/services/City_boundary/FeatureServer
- Layer: `CityBoundary` (`esriGeometryPolygon`)
- Owner: `Tooele_City`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
