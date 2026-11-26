# PGA Simplified Feature Service — Relative Earthquake Hazard

WorldWideView Rust data-source package for `arcgis.d11f08cd5419.l0`.

ArcGIS FeatureServer layer 'Relative Earthquake Hazard' from 'PGA_Simplified_FeatureService'. The Earthquake Interactive Maps presents a series of maps of earthquake hazards as part of EPA’s effort to assist water and wastewater utilities to develop resilience to seismic activity.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d11f08cd54194173a233a5098bcf888f
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/PGA_Simplified_FeatureService/FeatureServer
- Layer: `Relative Earthquake Hazard` (`esriGeometryPolygon`)
- Owner: `jtelech_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
