# Ward Boundary 2018 2022

WorldWideView Rust data-source package for `arcgis.348e01164857.l0`.

ArcGIS FeatureServer layer 'WardBoundary_20182022' from 'Ward Boundary 2018_2022'. (ARCHIVED) Delineates the current municipal wards in the Region, each of which serves as a geopolitical boundary. The boundaries include information on Councillors, Mayors, and the Regional Chair.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=348e011648574f16851459a08a65f8b3
- Service: https://services6.arcgis.com/ONZht79c8QWuX759/arcgis/rest/services/Ward_Boundary_2018_2022/FeatureServer
- Layer: `WardBoundary_20182022` (`esriGeometryPolygon`)
- Owner: `shahir.alam@peelregion.ca_RegionofPeel`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
