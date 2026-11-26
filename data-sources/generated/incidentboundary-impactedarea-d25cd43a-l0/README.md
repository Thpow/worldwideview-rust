# Incident Boundary — Impacted Area

WorldWideView Rust data-source package for `arcgis.d25cd43acd11.l0`.

ArcGIS FeatureServer layer 'ImpactedArea' from 'IncidentBoundary'. DC Water Incident Boundary

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d25cd43acd114acbbf995692cf3348ed
- Service: https://services.arcgis.com/hLFy8tUTEjJLRza1/arcgis/rest/services/IncidentBoundary/FeatureServer
- Layer: `ImpactedArea` (`esriGeometryPolygon`)
- Owner: `mlankadcwater`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
