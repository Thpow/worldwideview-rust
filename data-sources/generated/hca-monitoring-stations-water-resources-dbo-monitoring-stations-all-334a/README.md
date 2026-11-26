# HCA Monitoring Stations Water Resources

WorldWideView Rust data-source package for `arcgis.334a1e1303c9.l0`.

ArcGIS FeatureServer layer 'dbo.Monitoring_Stations_all' from 'HCA_Monitoring Stations_Water Resources'. Monitoring Station locations and descriptors. A consolidation of all engineering monitoring stations: PWQMN; PGMN; Water Quality - historical; Water Quality - Hamilton Harbour Remedial Action Plan; Snow Course.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=334a1e1303c947a2a70e275f6c9bca85
- Service: https://services1.arcgis.com/d0ZCwU7eGKVeNiEE/arcgis/rest/services/dbo_Monitoring_Stations_all/FeatureServer
- Layer: `dbo.Monitoring_Stations_all` (`esriGeometryPoint`)
- Owner: `hca.rwoodworth`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
