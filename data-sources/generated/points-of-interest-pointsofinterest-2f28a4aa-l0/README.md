# Points of Interest (shahir.alam@peelregion.ca Regionof Peel)

WorldWideView Rust data-source package for `arcgis.2f28a4aa168e.l0`.

ArcGIS FeatureServer layer 'PointsOfInterest' from 'Points of Interest'. Points of interest contains a wide array of locations and services covering items such as government offices, post offices, shopping centres, recreation centres, food banks, early years, and emergency services.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2f28a4aa168e40fba85afda276c7af39
- Service: https://services6.arcgis.com/ONZht79c8QWuX759/arcgis/rest/services/Points_of_Interest/FeatureServer
- Layer: `PointsOfInterest` (`esriGeometryPoint`)
- Owner: `shahir.alam@peelregion.ca_RegionofPeel`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
