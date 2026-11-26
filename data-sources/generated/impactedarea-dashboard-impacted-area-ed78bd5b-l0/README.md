# Impacted Area dashboard — Impacted Area

WorldWideView Rust data-source package for `arcgis.ed78bd5b13c9.l0`.

ArcGIS FeatureServer layer 'Impacted Area' from 'ImpactedArea_dashboard'. A feature layer view used to monitor the impacted area of an incident that emergency managers can use to assess affected populations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ed78bd5b13c94bdbb8439587cce42aaf
- Service: https://services2.arcgis.com/Rj8QhN9Wb2hxHgpN/arcgis/rest/services/ImpactedArea_dashboard_913eb0fb75d849f5aceff5fe6ffcf4bd/FeatureServer
- Layer: `Impacted Area` (`esriGeometryPolygon`)
- Owner: `ericqueller`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
