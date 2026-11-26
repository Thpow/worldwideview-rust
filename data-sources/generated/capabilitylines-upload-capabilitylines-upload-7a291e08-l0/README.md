# Capability Lines Upload

WorldWideView Rust data-source package for `arcgis.7a291e088cc5.l0`.

ArcGIS FeatureServer layer 'CapabilityLines_Upload' from 'CapabilityLines_Upload'. Polyline layer showing transmission capability for T-tap connections on transmission lines in the South and Central East regions of Alberta.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7a291e088cc54fdbbfb8012bc85d6f21
- Service: https://services5.arcgis.com/6czaFAhUmpKiwuMe/arcgis/rest/services/CapabilityLines_Upload/FeatureServer
- Layer: `CapabilityLines_Upload` (`esriGeometryPolyline`)
- Owner: `cthomas.aeso`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
