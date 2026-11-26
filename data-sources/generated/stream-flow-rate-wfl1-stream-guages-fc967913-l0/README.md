# Stream Flow Rate — Stream Guages

WorldWideView Rust data-source package for `arcgis.fc967913641f.l0`.

ArcGIS FeatureServer layer 'Stream Guages' from 'Stream Flow Rate_WFL1'. This map depicts the stream flow rates in cfs, as reported from stream gauges throughout the state of Utah. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc967913641f4b89a010def362a55678
- Service: https://services1.arcgis.com/wQnFk5ouCfPzTlPw/arcgis/rest/services/Stream_Flow_Rate_WFL1/FeatureServer
- Layer: `Stream Guages` (`esriGeometryPoint`)
- Owner: `scondon@esri.com_prof_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
