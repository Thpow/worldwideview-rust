# NOAFaults (aganas)

WorldWideView Rust data-source package for `arcgis.356cd3306c99.l0`.

ArcGIS FeatureServer layer 'NOAFaults_v4.0' from 'NOAFaults v4.0'. The NOAFAULTs database of active faults. A digital database of fault geometry and addional attributes (fault slip, past seismicity etc) primarily to support seismicity monitoring at the National Observatory of Athens (NOA)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=356cd3306c994007bd25687dbd44c4d5
- Service: https://services9.arcgis.com/nevghp4ANXYEmvD4/arcgis/rest/services/NOAFaults_v4.0/FeatureServer
- Layer: `NOAFaults_v4.0` (`esriGeometryPolyline`)
- Owner: `aganas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
