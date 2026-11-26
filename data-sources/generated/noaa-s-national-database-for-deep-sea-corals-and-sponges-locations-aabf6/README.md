# NOAA's National Database for Deep-sea Corals and Sponges — locations

WorldWideView Rust data-source package for `arcgis.aabf6845f3ed.l0`.

ArcGIS FeatureServer layer 'locations' from 'NOAA's National Database for Deep-sea Corals and Sponges'. Current database version: 20260416-1 - This layer contains presence-only point locations of observed occurrences of corals, sponges, and fish within NOAA’s National Database for Deep-sea Corals and Sponges. This dataset is an authoritative and comprehensive collection of the most recent and historical records for the US EEZ and beyond, created and 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aabf6845f3ed47eca8a5a1d538aec7c5
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/DSCRTP_NatDB/FeatureServer
- Layer: `locations` (`esriGeometryPoint`)
- Owner: `ncei_cds_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
