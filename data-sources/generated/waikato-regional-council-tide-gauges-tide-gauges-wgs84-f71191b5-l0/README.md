# Waikato Regional Council Tide Gauges — Tide Gauges WGS84

WorldWideView Rust data-source package for `arcgis.f71191b56df9.l0`.

ArcGIS FeatureServer layer 'Tide_Gauges_WGS84' from 'Waikato Regional Council Tide Gauges'. Waikato Regional Council's six tide monitoring stations. Attributes include a link to live tide monitoring data and conversion factors to convert the local vertical datum value used to NZVD2016 values. Data is WGS84 projection.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f71191b56df94f299f406870661bbf61
- Service: https://services.arcgis.com/2bzQ0Ix3iO7MItUa/arcgis/rest/services/Tide_Gauges_WGS84/FeatureServer
- Layer: `Tide_Gauges_WGS84` (`esriGeometryPoint`)
- Owner: `WaikatoRegionalCouncil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
