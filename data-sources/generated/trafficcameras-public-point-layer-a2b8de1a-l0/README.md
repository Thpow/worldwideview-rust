# Traffic Cameras Public — Point layer

WorldWideView Rust data-source package for `arcgis.a2b8de1a3675.l0`.

ArcGIS FeatureServer layer 'Point layer' from 'TrafficCameras_Public'. Hosted feature view for public to see traffic camera feeds.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a2b8de1a36754ce4b38ee37328c4d66c
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/TrafficCameras_Public/FeatureServer
- Layer: `Point layer` (`esriGeometryPoint`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
