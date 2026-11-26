# Snohomish County Hazard Viewer Layers — Earthquake Fault

WorldWideView Rust data-source package for `arcgis.625894c80796.l0`.

ArcGIS FeatureServer layer 'Earthquake Fault' from 'SnohomishCountyHazardViewerLayers'. Snohomish County Natural Hazard Explorer Application hazard explorer map service.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=625894c80796436cb02d6f8a061f68ce
- Service: https://services6.arcgis.com/z6WYi9VRHfgwgtyW/arcgis/rest/services/SnohomishCountyHazardViewerLayers/FeatureServer
- Layer: `Earthquake Fault` (`esriGeometryPolyline`)
- Owner: `SnocoGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
