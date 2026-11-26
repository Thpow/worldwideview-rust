# SRA for FHSZ in LRA: SRA for FHSZ in LRA

WorldWideView Rust data-source package for `arcgis.22aed043f1b0.l0`.

ArcGIS FeatureServer layer 'SRA for FHSZ in LRA' from 'SRA for FHSZ in LRA'. Subset layer of State Responsibility Area, intersected with county boundaries, to provide additional visual context for the Fire Hazard Severity Zones in LRA Application.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=22aed043f1b04f0483d9f143437748aa
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/SRA_for_FHSZ_in_LRA/FeatureServer
- Layer: `SRA for FHSZ in LRA` (`esriGeometryPolygon`)
- Owner: `prefire.calfire`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
