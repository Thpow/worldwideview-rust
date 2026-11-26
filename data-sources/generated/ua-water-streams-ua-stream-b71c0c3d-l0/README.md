# UA Water Streams — UA Stream

WorldWideView Rust data-source package for `arcgis.b71c0c3d90f2.l0`.

ArcGIS FeatureServer layer 'UA_Stream' from 'UA_Water_Streams'. City of Upper Arlington, Ohio Stream Data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b71c0c3d90f24624ae4eef0b215c5fd4
- Service: https://services5.arcgis.com/ImL8oyfZuCxsvjaT/arcgis/rest/services/UA_Water_Streams/FeatureServer
- Layer: `UA_Stream` (`esriGeometryPolyline`)
- Owner: `UpperArlingtonOhio`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
