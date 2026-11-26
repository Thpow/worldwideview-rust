# ReferralZone: ReferralZone

WorldWideView Rust data-source package for `arcgis.38cf51c240b3.l0`.

ArcGIS FeatureServer layer 'ReferralZone' from 'ReferralZone'. Areas within Clinton County, NY that fall within the GML Section 239M referral requirement. This includes areas 500 feet from: State and County Highways, State and County Lands, all Municipal Boundaries, and Agricultural District Lands.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=38cf51c240b34c31a527de14301b218c
- Service: https://services3.arcgis.com/33FPYaVQYNa7sFJ5/arcgis/rest/services/ReferralZone/FeatureServer
- Layer: `ReferralZone` (`esriGeometryPolygon`)
- Owner: `CutterL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
