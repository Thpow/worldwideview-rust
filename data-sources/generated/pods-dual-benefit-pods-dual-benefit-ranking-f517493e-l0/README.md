# PODs Dual Benefit — PODs dual benefit ranking

WorldWideView Rust data-source package for `arcgis.f517493ed356.l0`.

ArcGIS FeatureServer layer 'PODs dual benefit ranking' from 'PODs Dual Benefit'. This polygon layer displays Potential Operational Delineations (PODs) ranked as first, second, or third priority. PODs were delineated by fire staff from relevant Ranger Districts with the USDA Forest Service and by regional fire staff with the Washington Department of Natural Resources. PODs were prioritized based on their scores in the landscape 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f517493ed3564b06985289a94c21ba9a
- Service: https://services.arcgis.com/4x406oNViizbGo13/arcgis/rest/services/PODs_Qualitative_Ranking/FeatureServer
- Layer: `PODs dual benefit ranking` (`esriGeometryPolygon`)
- Owner: `aleksandar.dozic@dnr.wa.gov_wadnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
