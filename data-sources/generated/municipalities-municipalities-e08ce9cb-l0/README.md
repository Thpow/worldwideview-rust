# Municipalities

WorldWideView Rust data-source package for `arcgis.e08ce9cb25d4.l0`.

ArcGIS FeatureServer layer 'Municipalities' from 'Municipalities'. This datalayer was created for the purposes of providing an up-to-date polygon version of the city and town boundaries for the 351 municipalities of the Commonwealth of Massachusetts. Mapping was based on surveyed coordinates as recorded in the Harbor and Lands Commission Town Boundary Atlas, maintained by the survey section of MassDOT - Highway Di

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e08ce9cb25d446f3a00d68a658bd85f0
- Service: https://services1.arcgis.com/CiDFZRF8tPP0obyL/arcgis/rest/services/Municipalities/FeatureServer
- Layer: `Municipalities` (`esriGeometryPolygon`)
- Owner: `staff14`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
