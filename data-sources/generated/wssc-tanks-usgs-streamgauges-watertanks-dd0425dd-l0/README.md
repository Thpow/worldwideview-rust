# WSSC Tanks USGS Stream Gauges — WaterTanks

WorldWideView Rust data-source package for `arcgis.dd0425dd88e3.l0`.

ArcGIS FeatureServer layer 'WaterTanks' from 'WSSC_Tanks_USGS_StreamGauges'. Click on tank or stream gauge and see stream gauge graph

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd0425dd88e3426e816c4922350d7494
- Service: https://services1.arcgis.com/2AMmryypyA0xa1To/arcgis/rest/services/WSSC_Tanks_USGS_StreamGauges/FeatureServer
- Layer: `WaterTanks` (`esriGeometryPoint`)
- Owner: `jkasprz@wsscwater.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
