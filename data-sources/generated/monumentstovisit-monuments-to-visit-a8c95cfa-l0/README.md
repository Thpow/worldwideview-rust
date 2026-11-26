# Monuments To Visit

WorldWideView Rust data-source package for `arcgis.a8c95cfa80c9.l0`.

ArcGIS FeatureServer layer 'Monuments to visit' from 'MonumentsToVisit'. Monuments to visit in Ireland. This map highlights the locations of national monuments that are of interest for heritage tourism.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a8c95cfa80c94c8b944ac5cffbef54b7
- Service: https://services.arcgis.com/NzlPQPKn5QF9v2US/arcgis/rest/services/MonumentsToVisit/FeatureServer
- Layer: `Monuments to visit` (`esriGeometryPoint`)
- Owner: `nmcguirk_Env`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
