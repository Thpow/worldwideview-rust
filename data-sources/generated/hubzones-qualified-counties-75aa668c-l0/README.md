# HUBZones — Qualified Counties

WorldWideView Rust data-source package for `arcgis.75aa668c05e7.l0`.

ArcGIS FeatureServer layer 'Qualified Counties' from 'HUBZones'. Historically Underutilized Business Zones (HUB) Zones reflecting the expired redesignated zones as of July 1st, 2026

- ArcGIS item: https://www.arcgis.com/home/item.html?id=75aa668c05e74266b5d14369689c2f09
- Service: https://services6.arcgis.com/BAJNi3EgCdtQ1BCG/arcgis/rest/services/HUB_Zones/FeatureServer
- Layer: `Qualified Counties` (`esriGeometryPolygon`)
- Owner: `layermanager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
