# Community Safety Indicators Open Data — CSI OPEN DATA

WorldWideView Rust data-source package for `arcgis.0a239a5563a3.l0`.

ArcGIS FeatureServer layer 'CSI_OPEN_DATA' from 'Community Safety Indicators Open Data'. Community Safety Indicators (CSI) occurrences by reported date.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0a239a5563a344a3bbf8452504ed8d68
- Service: https://services.arcgis.com/S9th0jAJ7bqgIRjw/arcgis/rest/services/Major_Crime_Indicators_Open_Data/FeatureServer
- Layer: `CSI_OPEN_DATA` (`esriGeometryPoint`)
- Owner: `TorontoPoliceService`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
