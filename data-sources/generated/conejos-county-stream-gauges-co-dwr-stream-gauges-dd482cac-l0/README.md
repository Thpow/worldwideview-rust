# Conejos County Stream Gauges (CO DWR) — Stream Gauges

WorldWideView Rust data-source package for `arcgis.dd482cacdafd.l0`.

ArcGIS FeatureServer layer 'Stream Gauges' from 'Conejos County Stream Gauges (CO DWR)'. River gauges and reservoir storage in Conejos County from Colorado Division of Water Resources telemetry. Click a gauge for the live hydrograph.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd482cacdafd4c9c975a7c0e5e754789
- Service: https://services7.arcgis.com/qznFlX1g8SfaPebZ/arcgis/rest/services/Conejos_County_Stream_Gauges_DWR/FeatureServer
- Layer: `Stream Gauges` (`esriGeometryPoint`)
- Owner: `luge2242Costilla`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
