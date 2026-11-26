# Transportation Infrastructure of STC Region — Airports and Heliports

WorldWideView Rust data-source package for `arcgis.6fbdc89ce4f4.l0`.

ArcGIS FeatureServer layer 'Airports and Heliports' from 'Transportation Infrastructure of STC Region_WFL1'. This map shows all major roads (Interstate, State, and County), rail, airports/airfields, heliports, and public transit routes that run through the counties of Chemung, Schuyler, and Steuben. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6fbdc89ce4f449fca74306ac66711a46
- Service: https://services2.arcgis.com/qO6xd1V1VbSyViir/arcgis/rest/services/Transportation_Infrastructure_of_STC_Region_WFL1/FeatureServer
- Layer: `Airports and Heliports` (`esriGeometryPoint`)
- Owner: `stcrpdb`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
