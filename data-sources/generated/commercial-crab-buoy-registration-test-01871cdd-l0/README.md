# Commercial Crab Buoy Registration — Test

WorldWideView Rust data-source package for `arcgis.01871cdd4346.l0`.

ArcGIS FeatureServer layer 'Test' from 'Commercial Crab Buoy Registration'. Buoy registrations for commercial crab entities in the Coastal and Puget Sound. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=01871cdd434648519611706df414a778
- Service: https://services.arcgis.com/rcya3vExsaVBGUDp/arcgis/rest/services/service_9932f02723c841bfb091d7803834a77e/FeatureServer
- Layer: `Test` (`esriGeometryPoint`)
- Owner: `Fish.Maps@dfw.wa.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
