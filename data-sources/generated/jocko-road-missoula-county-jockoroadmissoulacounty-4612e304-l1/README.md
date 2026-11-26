# Jocko Road Missoula County

WorldWideView Rust data-source package for `arcgis.4612e3042ea5.l1`.

ArcGIS FeatureServer layer 'JockoRoadMissoulaCounty' from 'Jocko_Road_Missoula_County'. Using filed survey documents, satellite imagery, GPS, United States Forest Service (USFS) data to gather as many roads as possible within Missoula County, Montana

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4612e3042ea5426a906b144d7e7311e5
- Service: https://services2.arcgis.com/qQ6tqy9VSUry3ySt/arcgis/rest/services/JockoRoadMissoulaCounty/FeatureServer
- Layer: `JockoRoadMissoulaCounty` (`esriGeometryPolyline`)
- Owner: `dwallace_Lake_County_MT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
