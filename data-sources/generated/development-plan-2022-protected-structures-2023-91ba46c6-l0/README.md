# Development Plan 2022 — Protected Structures 2023

WorldWideView Rust data-source package for `arcgis.91ba46c67428.l0`.

ArcGIS FeatureServer layer 'Protected Structures 2023' from 'Development Plan 2022'. All Layers have been revised excluding FP TDP Zoning, FP LAP Zoning & Solar Strategy. Development Plan 2022 Feature Layer containing: Town Development, Local Area & Settlement Plan, Rural Area Types, Architectural Conservation Areas, Solar Farms Open for Consideration, Coastal Zones and Record of Protected Structures 2013-2019.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91ba46c6742844c7947f524dfc2d10db
- Service: https://services-eu1.arcgis.com/SEIHigRppeVyVssQ/arcgis/rest/services/Development_Plan_2022/FeatureServer
- Layer: `Protected Structures 2023` (`esriGeometryPoint`)
- Owner: `WexGISStaff`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
