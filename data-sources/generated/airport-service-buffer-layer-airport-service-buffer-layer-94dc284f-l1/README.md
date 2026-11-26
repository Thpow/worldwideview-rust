# Airport Service Buffer Layer

WorldWideView Rust data-source package for `arcgis.94dc284f8932.l1`.

ArcGIS FeatureServer layer 'Airport Service Buffer Layer' from 'Airport Service Buffer Layer'. This Feature Layer contains a polygon layer of 30 nautical mile buffers around each airport in the Minnesota state aviation system. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=94dc284f89324deaaf64deccdb8e0416
- Service: https://services.arcgis.com/qWbGMYB49y8mLbRt/arcgis/rest/services/Airport_Service_Buffer_Layer_(Public_View)/FeatureServer
- Layer: `Airport Service Buffer Layer` (`esriGeometryPolygon`)
- Owner: `damir.hrnjez_mndot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
