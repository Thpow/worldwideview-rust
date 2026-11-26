# Electric Vehicle Charging Stations

WorldWideView Rust data-source package for `arcgis.9a30b0404d2b.l0`.

ArcGIS FeatureServer layer 'Electric Vehicle Charging Stations' from 'Electric Vehicle Charging Stations'. This layer displays EV charging stations across New York City. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9a30b0404d2b49cf933941427e689862
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/Electric_Charging_NYSERDA/FeatureServer
- Layer: `Electric Vehicle Charging Stations` (`esriGeometryMultipoint`)
- Owner: `Zoe.VossLee_nyc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
