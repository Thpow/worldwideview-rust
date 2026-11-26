# Hazardous Waste Sites — HW Sites

WorldWideView Rust data-source package for `arcgis.b3a5ea13c719.l0`.

ArcGIS FeatureServer layer 'HW_Sites' from 'Hazardous Waste Sites'. The purpose of this data set is to provide a geographic representation of the location of all active hazardous waste sites as regulated by the NC Hazardous Waste Section. This dataset is intended for general planning and mapping purposes (rather than highly accurate analytical or public health purposes).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b3a5ea13c7194363bb4bb9fb8192974a
- Service: https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/HW_Sites/FeatureServer
- Layer: `HW_Sites` (`esriGeometryPoint`)
- Owner: `ldgrantham1_ncdenr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
