# Sewershed

WorldWideView Rust data-source package for `arcgis.959b1ebb0d00.l0`.

ArcGIS FeatureServer layer 'Sewershed' from 'Sewershed'. Boundaries delineating sewerable areas for the sanitary sewer system. (Polygon)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=959b1ebb0d004aefb50c820857331920
- Service: https://services1.arcgis.com/Mg7DLdfYcSWIaDnu/arcgis/rest/services/Sewershed/FeatureServer
- Layer: `Sewershed` (`esriGeometryPolygon`)
- Owner: `gis_lfucg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
