# WFIGS Interagency Fire Perimeters: Perimeters

WorldWideView Rust data-source package for `arcgis.5e72b1699bf7.l0`.

ArcGIS FeatureServer layer 'Perimeters' from 'WFIGS Interagency Fire Perimeters'. Best available perimeters for all known wildland fires in the United States. This data set is an ongoing project and as such, may be incomplete.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5e72b1699bf74eefb3f3aff6f4ba5511
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/WFIGS_Interagency_Perimeters/FeatureServer
- Layer: `Perimeters` (`esriGeometryPolygon`)
- Owner: `NIFC_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
