# Wards (gisteam CPD)

WorldWideView Rust data-source package for `arcgis.3f6a3dfe1711.l0`.

ArcGIS FeatureServer layer 'Wards' from 'Wards'. REQUIRED: A summary of the intentions with which the data set was developed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3f6a3dfe17114eddb9d920828de8dc0a
- Service: https://services2.arcgis.com/t3tlzCPfmaQzSWAk/arcgis/rest/services/Wards/FeatureServer
- Layer: `Wards` (`esriGeometryPolygon`)
- Owner: `gisteam_CPD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
