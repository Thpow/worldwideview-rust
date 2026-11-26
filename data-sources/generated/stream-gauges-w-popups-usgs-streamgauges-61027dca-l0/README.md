# Stream Gauges w/ PopUps — USGS Stream Gauges

WorldWideView Rust data-source package for `arcgis.61027dca49dd.l0`.

ArcGIS FeatureServer layer 'USGS_StreamGauges' from 'Stream Gauges w/ PopUps'. Information on the amount of water flowing in streams and rivers is critical to the management of water resources, emergency response to flooding, fisheries management, and many other uses. This layer provides access to near real-time stream gauge readings compiled from a variety of agencies and organizations. https://biohabitats.maps.arcgis.com/ho

- ArcGIS item: https://www.arcgis.com/home/item.html?id=61027dca49dd4795a26bd6b705057c51
- Service: https://services3.arcgis.com/E0jzW6yplmtrRw7o/arcgis/rest/services/Stream_Gauges/FeatureServer
- Layer: `USGS_StreamGauges` (`esriGeometryPoint`)
- Owner: `leif_kindberg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
