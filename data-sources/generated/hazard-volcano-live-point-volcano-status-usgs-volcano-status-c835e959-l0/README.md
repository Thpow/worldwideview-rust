# Hazard - Volcano - Live - Point - Volcano Status (USGS) — Volcano Status

WorldWideView Rust data-source package for `arcgis.c835e959a15a.l0`.

ArcGIS FeatureServer layer 'Volcano_Status' from 'Hazard - Volcano - Live - Point - Volcano Status (USGS)'. Live volcano status from USGS Volcanoes program. Indicates the current status of volcanoes with symbology reflecting each volcano watch, warning, or advisory in place.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c835e959a15a40f594eae179d1d1d7d1
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Volcano_Status_Public/FeatureServer
- Layer: `Volcano_Status` (`esriGeometryPoint`)
- Owner: `FEMA_Region9_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
