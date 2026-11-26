# HPCC Powerlines Buffer — HPCC Roads

WorldWideView Rust data-source package for `arcgis.d21295270b66.l7`.

ArcGIS FeatureServer layer 'HPCC_Roads' from 'HPCC Powerlines Buffer'. Data used to create a 70ft buffer around powerlines within the HPCC burn scar

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d21295270b6645f8830fea0ff7d66514
- Service: https://services1.arcgis.com/Pat8LQYI0Udhgy4G/arcgis/rest/services/HPCC_Powerlines_Buffer/FeatureServer
- Layer: `HPCC_Roads` (`esriGeometryPolyline`)
- Owner: `dheusinkveld_NMHU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
