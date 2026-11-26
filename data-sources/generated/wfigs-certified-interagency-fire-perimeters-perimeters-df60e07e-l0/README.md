# WFIGS Certified Interagency Fire Perimeters

WorldWideView Rust data-source package for `arcgis.df60e07e9ba6.l0`.

ArcGIS FeatureServer layer 'Perimeters' from 'WFIGS Certified Interagency Fire Perimeters'. Certified perimeters from the InFORM Final Fire Perimeter data set.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=df60e07e9ba64dddb6bdc99578d5b2a5
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/WFIGS_Interagency_Perimeters_Certified/FeatureServer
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
