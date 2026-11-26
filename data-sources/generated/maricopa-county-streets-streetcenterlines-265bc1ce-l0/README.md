# Maricopa County Streets — Street Centerlines

WorldWideView Rust data-source package for `arcgis.265bc1ce4120.l0`.

ArcGIS FeatureServer layer 'StreetCenterlines' from 'Maricopa County Streets'. The centerlines feature class is intended to show current and future street centerlines in Maricopa County, Arizona. The feature class is used for visual display, geocoding addresses and network navigation. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=265bc1ce41204283b56ea3bc59e70b1c
- Service: https://services.arcgis.com/ykpntM6e3tHvzKRJ/arcgis/rest/services/Maricopa_County_Streets/FeatureServer
- Layer: `StreetCenterlines` (`esriGeometryPolyline`)
- Owner: `MaricopaElectionsGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
