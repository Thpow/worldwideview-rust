# MaineDMR Lobster Management - LMA1 Restricted Area

WorldWideView Rust data-source package for `arcgis.89426263e71c.l0`.

ArcGIS FeatureServer layer 'LMA1_Restricted_Area' from 'MaineDMR Lobster Management - LMA1 Restricted Area'.  Closed to lobster/Jonah crab trap/pot persistent (traditional) buoy lines from October 1 to January 31.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=89426263e71c4633845cfe610ae09311
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/LMA1_Restricted_Area/FeatureServer
- Layer: `LMA1_Restricted_Area` (`esriGeometryPolygon`)
- Owner: `William.DeVoe@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
