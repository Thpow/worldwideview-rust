# California Evacuation Aggregation Layer — CA Evacuations

WorldWideView Rust data-source package for `arcgis.3ba86748155e.l0`.

ArcGIS FeatureServer layer 'CA_EVACUATIONS' from 'California Evacuation Aggregation Layer'. A CalOES-Hosted version of Evacuation data, aggregated via FME every 5 minutes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3ba86748155e4582954d6a0c217ecd3c
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/CA_EVACUATIONS_CalOESHosted_view/FeatureServer
- Layer: `CA_EVACUATIONS` (`esriGeometryPolygon`)
- Owner: `CalOESLaw_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
