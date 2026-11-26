# Solar Farms

WorldWideView Rust data-source package for `arcgis.37964386d43c.l126`.

ArcGIS FeatureServer layer 'Solar_Farms' from 'Solar_Farms'. Approved solar farm projects in Charlotte County based upon parcels. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=37964386d43c4894a996615af51d56af
- Service: https://services2.arcgis.com/IoP8rTGVw881evK3/arcgis/rest/services/Solar_Farms/FeatureServer
- Layer: `Solar_Farms` (`esriGeometryPolygon`)
- Owner: `GISDave50`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
