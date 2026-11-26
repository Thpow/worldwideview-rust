# NWS LSRs 24 Hour — lsr 24hour

WorldWideView Rust data-source package for `arcgis.c4708fc7f36c.l0`.

ArcGIS FeatureServer layer 'lsr_24hour' from 'NWS_LSRs_24_Hour'. An issue with the shapefile associated with this service has caused the service to break. Please see description below. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c4708fc7f36c494995a5196dd4da4c42
- Service: https://services1.arcgis.com/2iUE8l8JKrP2tygQ/arcgis/rest/services/NWS_LSRs_24_Hour/FeatureServer
- Layer: `lsr_24hour` (`esriGeometryPoint`)
- Owner: `rbagby_gema`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
