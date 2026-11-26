# Stream Gauges

WorldWideView Rust data-source package for `arcgis.429e5886908d.l8`.

ArcGIS FeatureServer layer 'Stream gauges' from 'Stream Gauges'. This feature layer displays information stream gauges in the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=429e5886908d4cef8df4bfef745008ac
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/Watersheds_With_Drought_Risk_WFL1/FeatureServer
- Layer: `Stream gauges` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
