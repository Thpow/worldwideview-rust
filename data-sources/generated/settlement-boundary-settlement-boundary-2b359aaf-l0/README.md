# Settlement Boundary (FOD Spatial)

WorldWideView Rust data-source package for `arcgis.2b359aafbaf7.l0`.

ArcGIS FeatureServer layer 'Settlement_Boundary' from 'Settlement_Boundary'. Settlement Boundaries within the Forest of Dean District. Taken from the Adopted Allocations Plan 28th June 2018.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2b359aafbaf746f0a51e110f7a011761
- Service: https://services-eu1.arcgis.com/U9TdzyuSbEnjj4tz/arcgis/rest/services/Settlement_Boundary/FeatureServer
- Layer: `Settlement_Boundary` (`esriGeometryPolygon`)
- Owner: `FOD_Spatial`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
