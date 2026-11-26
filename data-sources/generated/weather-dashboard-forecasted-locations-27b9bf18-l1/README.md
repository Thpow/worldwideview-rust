# Weather Dashboard — Forecasted Locations

WorldWideView Rust data-source package for `arcgis.27b9bf18a2cb.l1`.

ArcGIS FeatureServer layer 'Forecasted Locations' from 'Weather Dashboard'. Weather Dashboard

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27b9bf18a2cb4067bc7607215888d016
- Service: https://services1.arcgis.com/vHnIGBHHqDR6y0CR/arcgis/rest/services/Weather_Dashboard/FeatureServer
- Layer: `Forecasted Locations` (`esriGeometryPoint`)
- Owner: `abarnes_esriau`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
