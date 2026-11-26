# Petroleum Administration for Defense Districts (PADD): Petroleum Administration Defense Districts (PADD)

WorldWideView Rust data-source package for `arcgis.7ac1fefcccb1.l1`.

ArcGIS FeatureServer layer 'Petroleum Administration Defense Districts (PADD)' from 'Petroleum Administration for Defense Districts (PADD)'. A geographic aggregation of the 50 States and the District of Columbia into five Petroleum Administration for Defense Districts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ac1fefcccb149d7a8b3cd1ddaab7585
- Service: https://services7.arcgis.com/FGr1D95XCGALKXqM/arcgis/rest/services/PADD_EIA/FeatureServer
- Layer: `Petroleum Administration Defense Districts (PADD)` (`esriGeometryPolygon`)
- Owner: `EIA.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
