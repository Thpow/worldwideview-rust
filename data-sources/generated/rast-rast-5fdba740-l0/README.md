# RAST: RAST

WorldWideView Rust data-source package for `arcgis.5fdba7404c84.l0`.

ArcGIS FeatureServer layer 'RAST' from 'RAST'. The purpose of this data set is to provide a geographic representation of the location of Non-UST/AST incidents regulated by the NC Underground Storage Tank Section. This dataset is intended for general planning and mapping purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5fdba7404c8447e7ab2522a9c7a64b84
- Service: https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/RAST/FeatureServer
- Layer: `RAST` (`esriGeometryPoint`)
- Owner: `BNByers1_ncdenr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
