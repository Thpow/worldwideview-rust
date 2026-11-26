# California Coastal Trail — CoastWalk WebMerc

WorldWideView Rust data-source package for `arcgis.626002e77769.l0`.

ArcGIS FeatureServer layer 'CoastWalk_WebMerc' from 'California Coastal Trail'. OK TO USE IN WEB MAPS! Data reflects the 2008 Coastwalk California Survey of current and potential routes for the California Coastal Trail. Data projected to Web Mercator. Updated 2014 with boots on the ground.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=626002e777694b7bad74868ba535d0f5
- Service: https://services8.arcgis.com/WaN16ZOYGbXuJtAe/arcgis/rest/services/CCT_2008_SVS_Data_CCT082714_WebMerc/FeatureServer
- Layer: `CoastWalk_WebMerc` (`esriGeometryPolyline`)
- Owner: `ben_CCTA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
