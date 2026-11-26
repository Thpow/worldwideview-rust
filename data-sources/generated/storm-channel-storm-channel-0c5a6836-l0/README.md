# Storm Channel: STORM_CHANNEL

WorldWideView Rust data-source package for `arcgis.0c5a6836c527.l0`.

ArcGIS FeatureServer layer 'STORM_CHANNEL' from 'Storm Channel'. For use in the UEP Data Viewer. Storm Channels include manmade ditches and channels which indicate storm water flow.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c5a6836c52749489bfabf126816d1be
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Storm_Channel/FeatureServer
- Layer: `STORM_CHANNEL` (`esriGeometryPolyline`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
