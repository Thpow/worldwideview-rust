# NOAA's National Database for Deep-sea Corals and Sponges — Dscrtp NatDB

WorldWideView Rust data-source package for `arcgis.b664c55c156b.l0`.

ArcGIS FeatureServer layer 'DSCRTP_NatDB_FeatureLayer' from 'NOAA's National Database for Deep-sea Corals and Sponges '. Current database version: 20241219-1 - This layer contains presence-only point locations of observed occurrences of corals, sponges, and fish within NOAA’s National Database for Deep-sea Corals and Sponges. This dataset is an authoritative and comprehensive collection of the most recent and historical records for the US EEZ and beyond, created and 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b664c55c156b4b7ea9e03d72eacfee74
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/DSCRTP_NatDB_FeatureLayer/FeatureServer
- Layer: `DSCRTP_NatDB_FeatureLayer` (`esriGeometryPoint`)
- Owner: `ncei_cds_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
