# NOAFaults (254797)

WorldWideView Rust data-source package for `arcgis.a1177da0d8f3.l106`.

ArcGIS FeatureServer layer 'NOAFaults v7.0' from 'NOAFaults v7.0'. NOAFaults v7.0 : The NOAFAULTs database of active faults. A digital database of fault geometry and addional attributes (fault slip, past seismicity etc) primarily to support seismicity monitoring at the National Observatory of Athens (NOA). Copyright @NOA2025

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a1177da0d8f34a7792ebc2cef06eb831
- Service: https://services9.arcgis.com/nevghp4ANXYEmvD4/arcgis/rest/services/NOAFaults_v7_0/FeatureServer
- Layer: `NOAFaults v7.0` (`esriGeometryPolyline`)
- Owner: `aganas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
