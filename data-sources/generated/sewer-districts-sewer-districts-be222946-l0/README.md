# Sewer Districts: Sewer Districts

WorldWideView Rust data-source package for `arcgis.be222946aec3.l0`.

ArcGIS FeatureServer layer 'Sewer Districts' from 'Sewer Districts'. Sewer districts within King County, maintained for election purposes. These are incorporated district boundaries which do not always coincide with service area boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=be222946aec34e9f9d3562b9a16ae13a
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/SWRDST_AREA_417/FeatureServer
- Layer: `Sewer Districts` (`esriGeometryPolygon`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
