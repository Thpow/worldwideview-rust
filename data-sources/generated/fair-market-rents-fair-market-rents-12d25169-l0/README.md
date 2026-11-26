# Fair Market Rents

WorldWideView Rust data-source package for `arcgis.12d2516901f9.l0`.

ArcGIS FeatureServer layer 'FAIR_MARKET_RENTS' from 'Fair Market Rents'. Fair Market Rents (FMRs) represent the estimated amount (base rent + essential utilities) that a property in a given area typically rents for. The data are primarily used to determine payment standard amounts for the Housing Choice Voucher program. However, FMRs are also used to determine initial renewal rents for expiring project-based Section 8 c

- ArcGIS item: https://www.arcgis.com/home/item.html?id=12d2516901f947b5bb4da4e780e35f07
- Service: https://services.arcgis.com/VTyQ9soqVukalItT/arcgis/rest/services/Fair_Market_Rents/FeatureServer
- Layer: `FAIR_MARKET_RENTS` (`esriGeometryPolygon`)
- Owner: `HUD.Official.Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
