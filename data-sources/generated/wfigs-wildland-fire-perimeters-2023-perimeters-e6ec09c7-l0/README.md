# WFIGS - Wildland Fire Perimeters 2023 — Perimeters

WorldWideView Rust data-source package for `arcgis.e6ec09c7457b.l0`.

ArcGIS FeatureServer layer 'Perimeters' from 'WFIGS - Wildland Fire Perimeters 2023'. Perimeters for all reported wildland fires in the United States in 2023.Filter is set for California and Year=2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e6ec09c7457b48ddbc2ebedd0d3b133b
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/ArcGIS/rest/services/WFIGS_Interagency_Perimeters/FeatureServer
- Layer: `Perimeters` (`esriGeometryPolygon`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
