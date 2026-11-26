# NOAFaults

WorldWideView Rust data-source package for `arcgis.888795c3ce15.l0`.

ArcGIS FeatureServer layer 'noafaults' from 'NOAFaults v2.1'. The NOAFAULTs database of active faults. A digital database of fault geometry and addional attributes (fault slip, past seismicity etc) primarily to support seismicity monitoring at the National Observatory of Athens (NOA)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=888795c3ce15419abdfc8af2a3bc4862
- Service: https://services9.arcgis.com/nevghp4ANXYEmvD4/arcgis/rest/services/noafaults/FeatureServer
- Layer: `noafaults` (`esriGeometryPolyline`)
- Owner: `aganas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
