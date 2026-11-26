# Fault Zones — faults

WorldWideView Rust data-source package for `arcgis.36dce6e0de34.l0`.

ArcGIS FeatureServer layer 'faults' from 'Fault Zones'. Fault Lines, USGS

- ArcGIS item: https://www.arcgis.com/home/item.html?id=36dce6e0de344ea4a7e4856dc0b4e5bf
- Service: https://services5.arcgis.com/0Q6HuHqqcg7Zo8zH/arcgis/rest/services/Fault_Lines/FeatureServer
- Layer: `faults` (`esriGeometryPolyline`)
- Owner: `cobiuser1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
