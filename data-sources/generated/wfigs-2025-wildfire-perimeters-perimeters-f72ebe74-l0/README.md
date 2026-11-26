# WFIGS 2025 Wildfire Perimeters: Perimeters

WorldWideView Rust data-source package for `arcgis.f72ebe741e3b.l0`.

ArcGIS FeatureServer layer 'Perimeters' from 'WFIGS 2025 Wildfire Perimeters'. Perimeters for all reported wildland fires in the United States in 2026 to date. This is service is authoritative, public and hosted by NIFC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f72ebe741e3b4f0db376b4e765728339
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/WFIGS_Interagency_Perimeters_YearToDate/FeatureServer
- Layer: `Perimeters` (`esriGeometryPolygon`)
- Owner: `egis.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
