# AQ Facility Map — ethan Test1

WorldWideView Rust data-source package for `arcgis.56ed5a7f4c49.l0`.

ArcGIS FeatureServer layer 'ethan_Test1' from 'AQ_Facility_Map'. Geographic representation of all active facilities as regulated by the NC Division of Air Quality. This data set is intended for general planning and mapping purposes (rather than highly accurate analytical or public health purposes).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=56ed5a7f4c49478b85b5505ef37a4198
- Service: https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/ethan_Test1/FeatureServer
- Layer: `ethan_Test1` (`esriGeometryPoint`)
- Owner: `mrhoskins_ncdenr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
