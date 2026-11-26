# winterops public data — Current Event Street Status

WorldWideView Rust data-source package for `arcgis.35c7ff7bdd75.l0`.

ArcGIS FeatureServer layer 'Current_Event_Street_Status' from 'winterops_public_data'. WinterOps snowplow public data source item

- ArcGIS item: https://www.arcgis.com/home/item.html?id=35c7ff7bdd754848a881f6fadd9d0576
- Service: https://services.arcgis.com/JyZag7oO4NteHGiq/arcgis/rest/services/winterops_public_data/FeatureServer
- Layer: `Current_Event_Street_Status` (`esriGeometryPolyline`)
- Owner: `caggisadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
