# City Limits — Publish PRMD BASE BND CTY Limits

WorldWideView Rust data-source package for `arcgis.c50efa02b1ca.l0`.

ArcGIS FeatureServer layer 'PUBLISH_PRMD_BASE_BND_CTY_LIMITS' from 'City Limits'. City Limit boundaries within Sonoma County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c50efa02b1ca488a95fda5f6f3f825ff
- Service: https://services1.arcgis.com/P5Mv5GY5S66M8Z1Q/arcgis/rest/services/City_Limits_PSGIS/FeatureServer
- Layer: `PUBLISH_PRMD_BASE_BND_CTY_LIMITS` (`esriGeometryPolygon`)
- Owner: `sc_prmdgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
