# TAZ Demographic Data — TAZ Demog Detail Reconciled

WorldWideView Rust data-source package for `arcgis.c3caea8ac600.l0`.

ArcGIS FeatureServer layer 'TAZDemogDetail_Reconciled' from 'TAZ DemographicData'. Official TAZ boundary and demographic estimates as of July 2022 for COMPASS Member Agencies, COMPASS staff, and Open Data Center 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c3caea8ac6004adb9de9a024919f58cb
- Service: https://swidrdc.org/arcgis/rest/services/CompassMembers/TAZ_demographicsOpenData/FeatureServer
- Layer: `TAZDemogDetail_Reconciled` (`esriGeometryPolygon`)
- Owner: `COMPASS_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
