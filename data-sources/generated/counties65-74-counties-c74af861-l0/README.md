# Counties65 74 — Counties

WorldWideView Rust data-source package for `arcgis.c74af8613d66.l0`.

ArcGIS FeatureServer layer 'Counties' from 'Counties65_74'. counties vaccinating 65 to 74 y.o.'s

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c74af8613d66429f83b50b4e4edb83be
- Service: https://services1.arcgis.com/mpVYz37anSdrK4d8/arcgis/rest/services/Counties65_74/FeatureServer
- Layer: `Counties` (`esriGeometryPolygon`)
- Owner: `ADHS_GIS_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
