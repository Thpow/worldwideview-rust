# StormWater Assets — Storm Manholes

WorldWideView Rust data-source package for `arcgis.dae47ad2e0aa.l0`.

ArcGIS FeatureServer layer 'Storm Manholes' from 'StormWater_Assets'. The City of Ocala's stormwater system.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dae47ad2e0aa4f3392e135317c1834b7
- Service: https://gis.ocalafl.org/arcgis/rest/services/Public/StormWater_Assets/FeatureServer
- Layer: `Storm Manholes` (`esriGeometryPoint`)
- Owner: `Ocala_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
