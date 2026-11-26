# Sewer Network Line Collection — Sewer Gravity Main

WorldWideView Rust data-source package for `arcgis.f829dba0b05c.l315001`.

ArcGIS FeatureServer layer 'SewerGravityMain' from 'SewerNetworkLineCollection'. The Sewer Network Line Collection contains the lines which deliver your utility resource. Lines can be connected to other lines, junctions, and devices. Lines can be contained within assemblies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f829dba0b05c436c84b020b3aef17b08
- Service: https://services3.arcgis.com/icrWMv7eBkctFu1f/arcgis/rest/services/SewerNetworkLineCollection/FeatureServer
- Layer: `SewerGravityMain` (`esriGeometryPolyline`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
