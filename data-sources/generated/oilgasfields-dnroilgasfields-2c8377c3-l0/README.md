# DNR Oil Gas Fields

WorldWideView Rust data-source package for `arcgis.2c8377c3de4e.l0`.

ArcGIS FeatureServer layer 'DNROilGasFields' from 'OilGasFields'. These fields data for fields that have oil and gas natural resources presne located in the state of Utah. This data was produced from the Division of Oil, Gas and Mining. This data was updated 1-5-2018. To get data that is updated go to https://gis.utah.gov/data/energy/oil-gas/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c8377c3de4e4709b83fefc4f5b4116b
- Service: https://services.arcgis.com/ZzrwjTRez6FJiOq4/arcgis/rest/services/OilGasFields/FeatureServer
- Layer: `DNROilGasFields` (`esriGeometryPolygon`)
- Owner: `tomthompson1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
