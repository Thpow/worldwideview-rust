# Fiber

WorldWideView Rust data-source package for `arcgis.0e7cb66e298f.l0`.

ArcGIS FeatureServer layer 'Fiber' from 'KaneFiber_Fiber_10012018_View_ReadOnly'. This data is a representation of Fiber associated with the Kane County Fiber network. Both the Kane County Division of Transportation and the Kane County IT Department own and maintain fiber within the County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0e7cb66e298f4bf888bed9e93e83be6d
- Service: https://services1.arcgis.com/oRKmdBXD6EbdmVgJ/arcgis/rest/services/KaneFiber_Fiber_10012018_View_ReadOnly/FeatureServer
- Layer: `Fiber` (`esriGeometryPolyline`)
- Owner: `KDOT_Lebo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
