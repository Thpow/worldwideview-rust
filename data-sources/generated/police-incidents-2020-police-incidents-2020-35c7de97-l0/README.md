# Police_Incidents_2020: Police_Incidents_2020

WorldWideView Rust data-source package for `arcgis.35c7de976a60.l0`.

ArcGIS FeatureServer layer 'Police_Incidents_2020' from 'Police_Incidents_2020'. Police Incidents for 2020 from the Police Information Management System (PIMS). This data set is updated daily. The reportedDateTime field is shown in UTC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=35c7de976a60450bb894fc7aeb68aef6
- Service: https://services.arcgis.com/afSMGVsC7QlRK1kZ/arcgis/rest/services/Police_Incidents_2020/FeatureServer
- Layer: `Police_Incidents_2020` (`esriGeometryPoint`)
- Owner: `City_of_Minneapolis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
