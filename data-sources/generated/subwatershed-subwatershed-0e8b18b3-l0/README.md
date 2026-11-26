# Subwatershed

WorldWideView Rust data-source package for `arcgis.0e8b18b30de2.l0`.

ArcGIS FeatureServer layer 'Subwatershed' from 'Subwatershed'. Boundaries delineating surface drainage. (Line)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0e8b18b30de245d4904857f693c22cef
- Service: https://services1.arcgis.com/Mg7DLdfYcSWIaDnu/arcgis/rest/services/Subwatershed/FeatureServer
- Layer: `Subwatershed` (`esriGeometryPolygon`)
- Owner: `gis_lfucg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
