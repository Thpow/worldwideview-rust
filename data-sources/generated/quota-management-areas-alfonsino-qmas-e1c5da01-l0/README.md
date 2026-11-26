# Quota Management Areas — Alfonsino QMAs

WorldWideView Rust data-source package for `arcgis.e1c5da014c30.l0`.

ArcGIS FeatureServer layer 'Alfonsino QMAs' from 'Quota Management Areas'. Quota management areas (QMA's) are defined areas used to manage species within the Quota Management System (QMS).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e1c5da014c304722b085e56cd655c20c
- Service: https://geospatial.mpi.govt.nz/portal/rest/services/MARINE/Quota_Management_Areas/FeatureServer
- Layer: `Alfonsino QMAs` (`esriGeometryPolygon`)
- Owner: `MPIGeospatialManagement`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
